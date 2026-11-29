//! Font & icon asset discovery without spawning `fc-list` subprocesses.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FontAssetSet {
    pub font_dirs: Vec<PathBuf>,
    pub material_symbols_path: Option<PathBuf>,
}

/// Scans standard XDG user and system font directories for Material Symbols & UI fonts.
#[must_use]
pub fn discover_font_assets() -> FontAssetSet {
    let mut dirs_list = Vec::new();
    if let Some(data_home) = dirs::data_local_dir() {
        let user_fonts = data_home.join("fonts");
        if user_fonts.is_dir() {
            dirs_list.push(user_fonts);
        }
    }
    let xdg_data_dirs = std::env::var("XDG_DATA_DIRS")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".to_string());
    for base in xdg_data_dirs.split(':').filter(|s| !s.is_empty()) {
        let p = PathBuf::from(base).join("fonts");
        if p.is_dir() && !dirs_list.contains(&p) {
            dirs_list.push(p);
        }
    }
    let xdg_config_dirs = std::env::var("XDG_CONFIG_DIRS")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| "/etc/xdg".to_string());
    for base in xdg_config_dirs.split(':').filter(|s| !s.is_empty()) {
        let p = PathBuf::from(base).join("quickshell/caelestia/assets/fonts");
        if p.is_dir() && !dirs_list.contains(&p) {
            dirs_list.push(p);
        }
    }

    let mut material_symbols_path = None;
    for dir in &dirs_list {
        if let Some(found) = find_material_symbols(dir, 3) {
            material_symbols_path = Some(found);
            break;
        }
    }

    FontAssetSet {
        font_dirs: dirs_list,
        material_symbols_path,
    }
}

fn find_material_symbols(dir: &Path, depth: u8) -> Option<PathBuf> {
    if depth == 0 {
        return None;
    }
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = find_material_symbols(&path, depth - 1) {
                return Some(found);
            }
            continue;
        }
        if let Some(name) = path.file_name().and_then(|n| n.to_str())
            && name.to_ascii_lowercase().contains("materialsymbols")
            && (name.ends_with(".ttf") || name.ends_with(".otf"))
        {
            return Some(path);
        }
    }
    None
}
