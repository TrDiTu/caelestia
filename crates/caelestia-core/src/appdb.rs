//! XDG `.desktop` application scanner, frequency tracker, and shell-free `Exec=` parser.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;

use crate::CoreError;

const MAX_DESKTOP_FILE_BYTES: u64 = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DesktopEntry {
    pub id: String,
    pub name: String,
    pub generic_name: String,
    pub comment: String,
    pub exec: String,
    pub icon: String,
    pub startup_wm_class: String,
    pub categories: Vec<String>,
    pub keywords: Vec<String>,
    pub no_display: bool,
    pub terminal: bool,
    pub desktop_path: PathBuf,
}

#[derive(Debug, Default)]
pub struct AppDb {
    entries: HashMap<String, DesktopEntry>,
    frequencies: HashMap<String, u32>,
}

impl AppDb {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns standard XDG application directories ordered from highest to lowest precedence.
    #[must_use]
    pub fn default_xdg_dirs() -> Vec<PathBuf> {
        let mut dirs_list = Vec::new();
        if let Some(data_home) = dirs::data_local_dir() {
            dirs_list.push(data_home.join("applications"));
            dirs_list.push(data_home.join("flatpak/exports/share/applications"));
        }
        let xdg_data_dirs = std::env::var("XDG_DATA_DIRS")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| "/usr/local/share:/usr/share".to_string());
        for base in xdg_data_dirs.split(':').filter(|s| !s.is_empty()) {
            let app_dir = PathBuf::from(base).join("applications");
            if !dirs_list.contains(&app_dir) {
                dirs_list.push(app_dir);
            }
        }
        let system_flatpak = PathBuf::from("/var/lib/flatpak/exports/share/applications");
        if !dirs_list.contains(&system_flatpak) {
            dirs_list.push(system_flatpak);
        }
        dirs_list
    }

    /// Scans XDG `.desktop` directories in precedence order (earlier directories win on ID collision).
    pub fn scan_dirs(&mut self, dirs: &[PathBuf]) -> Result<usize, CoreError> {
        self.entries.clear();
        for dir in dirs {
            if !dir.is_dir() {
                continue;
            }
            self.scan_dir_recursive(dir, dir)?;
        }
        Ok(self.entries.len())
    }

    fn scan_dir_recursive(&mut self, root: &Path, current: &Path) -> Result<(), CoreError> {
        let Ok(read_dir) = fs::read_dir(current) else {
            return Ok(());
        };
        for item in read_dir.flatten() {
            let path = item.path();
            if path.is_dir() {
                self.scan_dir_recursive(root, &path)?;
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
                continue;
            }
            let Ok(meta) = fs::metadata(&path) else {
                continue;
            };
            if meta.len() > MAX_DESKTOP_FILE_BYTES {
                continue;
            }
            let Ok(rel) = path.strip_prefix(root) else {
                continue;
            };
            let id = rel
                .to_string_lossy()
                .replace('/', "-")
                .trim_end_matches(".desktop")
                .to_string();
            if let Some(entry) = parse_desktop_file(&id, &path) {
                self.entries.entry(id).or_insert(entry);
            }
        }
        Ok(())
    }

    /// Loads app launch frequencies from a JSON file (`{ "app_id": count }`).
    pub fn load_frequencies(&mut self, path: &Path) -> Result<(), CoreError> {
        if !path.exists() {
            return Ok(());
        }
        let meta = fs::metadata(path)?;
        if meta.len() > MAX_DESKTOP_FILE_BYTES {
            return Err(CoreError::InvalidInput(
                "frequency database exceeds 1 MiB".into(),
            ));
        }
        let raw = fs::read_to_string(path)?;
        let parsed: HashMap<String, u32> = serde_json::from_str(&raw)?;
        self.frequencies = parsed;
        Ok(())
    }

    /// Atomically persists app launch frequencies with `0600` permissions.
    pub fn save_frequencies(&self, path: &Path) -> Result<(), CoreError> {
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .ok_or_else(|| CoreError::InvalidInput("invalid frequency path".into()))?;
        fs::create_dir_all(parent)?;
        let mut tmp = NamedTempFile::new_in(parent)?;
        tmp.as_file()
            .set_permissions(fs::Permissions::from_mode(0o600))?;
        let json = serde_json::to_vec_pretty(&self.frequencies)?;
        tmp.write_all(&json)?;
        tmp.as_file().sync_all()?;
        tmp.persist(path).map_err(|e| CoreError::Io(e.error))?;
        Ok(())
    }

    pub fn increment_frequency(&mut self, id: &str) {
        let count = self.frequencies.entry(id.to_string()).or_insert(0);
        *count = count.saturating_add(1);
    }

    #[must_use]
    pub fn frequency(&self, id: &str) -> u32 {
        self.frequencies.get(id).copied().unwrap_or(0)
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns visible entries ranked by `(is_favourite, descending frequency, ascending name)`.
    #[must_use]
    pub fn ranked(&self, favourites: &[String]) -> Vec<&DesktopEntry> {
        let mut list: Vec<&DesktopEntry> =
            self.entries.values().filter(|e| !e.no_display).collect();
        list.sort_by(|a, b| {
            let a_not_fav = u8::from(!favourites.iter().any(|f| f == &a.id));
            let b_not_fav = u8::from(!favourites.iter().any(|f| f == &b.id));
            let a_freq = self.frequency(&a.id);
            let b_freq = self.frequency(&b.id);
            (a_not_fav, Reverse(a_freq), a.name.to_lowercase()).cmp(&(
                b_not_fav,
                Reverse(b_freq),
                b.name.to_lowercase(),
            ))
        });
        list
    }

    /// Filters visible entries by case-insensitive substring match, preserving rank order.
    #[must_use]
    pub fn search(&self, query: &str, favourites: &[String]) -> Vec<&DesktopEntry> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return self.ranked(favourites);
        }
        self.ranked(favourites)
            .into_iter()
            .filter(|e| {
                e.name.to_lowercase().contains(&q)
                    || e.generic_name.to_lowercase().contains(&q)
                    || e.comment.to_lowercase().contains(&q)
                    || e.id.to_lowercase().contains(&q)
                    || e.keywords.iter().any(|k| k.to_lowercase().contains(&q))
            })
            .collect()
    }

    /// Builds a shell-free `std::process::Command` from an entry's `Exec=` line.
    pub fn build_command(entry: &DesktopEntry) -> Result<Command, CoreError> {
        let argv = parse_exec_argv(&entry.exec);
        let Some((prog, args)) = argv.split_first() else {
            return Err(CoreError::InvalidInput("empty desktop Exec line".into()));
        };
        let mut cmd = Command::new(prog);
        cmd.args(args);
        Ok(cmd)
    }
}

/// Tokenizes an XDG `Exec=` string into argv without invoking `sh -c`, stripping `%` field codes.
#[must_use]
pub fn parse_exec_argv(exec: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_token = false;
    let mut quote: Option<char> = None;
    let mut chars = exec.chars().peekable();

    while let Some(ch) = chars.next() {
        match (quote, ch) {
            (None, '"') | (None, '\'') => {
                quote = Some(ch);
                in_token = true;
            }
            (Some(q), c) if c == q => {
                quote = None;
            }
            (Some('"'), '\\') | (None, '\\') => {
                if let Some(escaped) = chars.next() {
                    current.push(escaped);
                    in_token = true;
                }
            }
            (None, c) if c.is_whitespace() => {
                if in_token {
                    push_filtered_token(&mut tokens, &mut current);
                    in_token = false;
                }
            }
            (_, c) => {
                current.push(c);
                in_token = true;
            }
        }
    }
    if in_token {
        push_filtered_token(&mut tokens, &mut current);
    }
    tokens
}

fn push_filtered_token(tokens: &mut Vec<String>, current: &mut String) {
    let tok = std::mem::take(current);
    if !is_xdg_field_code(&tok) {
        tokens.push(tok);
    }
}

fn is_xdg_field_code(tok: &str) -> bool {
    matches!(
        tok,
        "%f" | "%F" | "%u" | "%U" | "%d" | "%D" | "%n" | "%N" | "%i" | "%c" | "%k" | "%v" | "%m"
    )
}

fn parse_desktop_file(id: &str, path: &Path) -> Option<DesktopEntry> {
    let raw = fs::read_to_string(path).ok()?;
    let mut in_desktop_entry = false;
    let mut entry_type = String::new();
    let mut name = String::new();
    let mut generic_name = String::new();
    let mut comment = String::new();
    let mut exec = String::new();
    let mut icon = String::new();
    let mut startup_wm_class = String::new();
    let mut categories = Vec::new();
    let mut keywords = Vec::new();
    let mut no_display = false;
    let mut hidden = false;
    let mut terminal = false;

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_desktop_entry = trimmed == "[Desktop Entry]";
            continue;
        }
        if !in_desktop_entry {
            continue;
        }
        let Some((key, val)) = trimmed.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let val = val.trim();
        match key {
            "Type" => entry_type = val.to_string(),
            "Name" => name = val.to_string(),
            "GenericName" => generic_name = val.to_string(),
            "Comment" => comment = val.to_string(),
            "Exec" => exec = val.to_string(),
            "Icon" => icon = val.to_string(),
            "StartupWMClass" => startup_wm_class = val.to_string(),
            "Categories" => {
                categories = val
                    .split(';')
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect();
            }
            "Keywords" => {
                keywords = val
                    .split(';')
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect();
            }
            "NoDisplay" => no_display = val.eq_ignore_ascii_case("true"),
            "Hidden" => hidden = val.eq_ignore_ascii_case("true"),
            "Terminal" => terminal = val.eq_ignore_ascii_case("true"),
            _ => {}
        }
    }

    if entry_type != "Application" || hidden || name.is_empty() || exec.is_empty() {
        return None;
    }

    Some(DesktopEntry {
        id: id.to_string(),
        name,
        generic_name,
        comment,
        exec,
        icon,
        startup_wm_class,
        categories,
        keywords,
        no_display,
        terminal,
        desktop_path: path.to_path_buf(),
    })
}
