//! `caelestia scheme` and `caelestia wallpaper` subcommands.

use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use caelestia_config::theme::Scheme;
use clap::{Args, Subcommand};
use tempfile::NamedTempFile;

#[derive(Debug, Args)]
pub struct WallpaperArgs {
    /// Set wallpaper from file path.
    #[arg(short = 'f', long)]
    pub file: Option<PathBuf>,
    /// Print current wallpaper path.
    #[arg(short = 'p', long)]
    pub print: bool,
    /// Pick a random wallpaper from directory.
    #[arg(short = 'r', long)]
    pub random: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct SchemeArgs {
    #[command(subcommand)]
    pub action: SchemeAction,
}

#[derive(Debug, Subcommand)]
pub enum SchemeAction {
    /// Print current scheme JSON.
    Get,
    /// List available scheme modes.
    List {
        #[arg(long)]
        flat: bool,
    },
    /// Update scheme name/flavour/mode in `scheme.json`.
    Set {
        #[arg(short = 'n', long)]
        name: Option<String>,
        #[arg(short = 'f', long)]
        flavour: Option<String>,
        #[arg(short = 'm', long)]
        mode: Option<String>,
    },
}

fn state_dir() -> Result<PathBuf> {
    if let Ok(override_dir) = std::env::var("CAELESTIA_STATE_DIR")
        && !override_dir.is_empty()
    {
        return Ok(PathBuf::from(override_dir));
    }
    let base = dirs::state_dir()
        .or_else(|| dirs::home_dir().map(|h| h.join(".local/state")))
        .context("cannot resolve XDG_STATE_HOME")?;
    Ok(base.join("caelestia"))
}

pub fn run_scheme(args: SchemeArgs) -> Result<()> {
    let scheme_path = state_dir()?.join("scheme.json");
    match args.action {
        SchemeAction::Get => {
            let scheme = Scheme::load_or_default(&scheme_path)?;
            println!("{}", serde_json::to_string_pretty(&scheme)?);
        }
        SchemeAction::List { flat } => {
            let scheme = Scheme::load_or_default(&scheme_path)?;
            let schemes_dir = state_dir()?.join("schemes");
            let mut entries = Vec::new();
            if schemes_dir.is_dir()
                && let Ok(names) = fs::read_dir(&schemes_dir)
            {
                for name_entry in names.flatten() {
                    let name_path = name_entry.path();
                    if !name_path.is_dir() {
                        continue;
                    }
                    let name = name_entry.file_name().to_string_lossy().into_owned();
                    if let Ok(flavours) = fs::read_dir(&name_path) {
                        for flav_entry in flavours.flatten() {
                            let flav_path = flav_entry.path();
                            if !flav_path.is_dir() {
                                continue;
                            }
                            let flavour = flav_entry.file_name().to_string_lossy().into_owned();
                            if let Ok(modes) = fs::read_dir(&flav_path) {
                                for mode_entry in modes.flatten() {
                                    let p = mode_entry.path();
                                    if p.extension().and_then(|e| e.to_str()) == Some("txt")
                                        && let Some(stem) = p.file_stem().and_then(|s| s.to_str())
                                    {
                                        entries.push((
                                            name.clone(),
                                            flavour.clone(),
                                            stem.to_string(),
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if entries.is_empty() {
                entries.push((scheme.name, scheme.flavour, scheme.mode));
            }
            entries.sort();
            if flat {
                for (n, f, m) in &entries {
                    println!("{n}/{f}/{m}");
                }
            } else {
                for (n, f, m) in &entries {
                    println!("{n}: {f} ({m})");
                }
            }
        }
        SchemeAction::Set {
            name,
            flavour,
            mode,
        } => {
            let mut val: serde_json::Value = if scheme_path.exists() {
                let raw = fs::read_to_string(&scheme_path)?;
                serde_json::from_str(&raw)?
            } else {
                serde_json::json!({})
            };
            if let Some(obj) = val.as_object_mut() {
                if let Some(n) = name {
                    obj.insert("name".into(), serde_json::Value::String(n));
                }
                if let Some(f) = flavour {
                    obj.insert("flavour".into(), serde_json::Value::String(f));
                }
                if let Some(m) = mode {
                    obj.insert("mode".into(), serde_json::Value::String(m));
                }
            }
            write_atomic_0600(&scheme_path, &serde_json::to_vec_pretty(&val)?)?;
        }
    }
    Ok(())
}

pub fn run_wallpaper(args: WallpaperArgs) -> Result<()> {
    let wp_dir = state_dir()?.join("wallpaper");
    let path_txt = wp_dir.join("path.txt");

    if args.print || (args.file.is_none() && args.random.is_none()) {
        if path_txt.exists() {
            print!("{}", fs::read_to_string(&path_txt)?);
        }
        return Ok(());
    }

    if let Some(file) = args.file {
        let canonical = file
            .canonicalize()
            .with_context(|| format!("wallpaper not found: {}", file.display()))?;
        if !canonical.is_file() {
            anyhow::bail!("wallpaper path is not a regular file");
        }
        let line = format!("{}\n", canonical.display());
        write_atomic_0600(&path_txt, line.as_bytes())?;
        println!("{}", canonical.display());
    } else if let Some(dir) = args.random {
        let entries: Vec<PathBuf> = fs::read_dir(&dir)?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_file())
            .collect();
        let chosen = entries
            .first()
            .context("no wallpaper files found in directory")?;
        let canonical = chosen.canonicalize()?;
        let line = format!("{}\n", canonical.display());
        write_atomic_0600(&path_txt, line.as_bytes())?;
        println!("{}", canonical.display());
    }
    Ok(())
}

fn write_atomic_0600(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .context("invalid target parent directory")?;
    fs::create_dir_all(parent)?;
    let mut tmp = NamedTempFile::new_in(parent)?;
    tmp.as_file()
        .set_permissions(fs::Permissions::from_mode(0o600))?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path).map_err(|e| e.error)?;
    Ok(())
}
