//! Persistent config store with atomic writes and `notify` live file watching.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use tempfile::NamedTempFile;

use crate::ConfigError;
use crate::quarantine::{QuarantineReport, parse_and_quarantine, write_quarantine_file};
use crate::schema::ConfigRoot;

const MAX_CONFIG_BYTES: u64 = 1024 * 1024;

/// Manages loading, saving, quarantining, and watching `config.toml`.
#[derive(Debug, Clone)]
pub struct ConfigStore {
    config_path: PathBuf,
    quarantine_path: PathBuf,
}

impl ConfigStore {
    /// Creates a store for the default XDG path (`~/.config/caelestia/config.toml`).
    pub fn default_xdg() -> Result<Self, ConfigError> {
        let base = dirs::config_dir().ok_or(ConfigError::MissingXdgDir("XDG_CONFIG_HOME"))?;
        Ok(Self::from_path(base.join("caelestia").join("config.toml")))
    }

    /// Creates a store targeting an explicit `config.toml` path.
    #[must_use]
    pub fn from_path(config_path: impl Into<PathBuf>) -> Self {
        let config_path = config_path.into();
        let quarantine_path = config_path.with_file_name("config.quarantine.toml");
        Self {
            config_path,
            quarantine_path,
        }
    }

    #[must_use]
    pub fn config_path(&self) -> &Path {
        &self.config_path
    }

    #[must_use]
    pub fn quarantine_path(&self) -> &Path {
        &self.quarantine_path
    }

    /// Loads `config.toml` (returning defaults if absent) and quarantines unknown/corrupt keys.
    pub fn load_or_default(&self) -> Result<(ConfigRoot, QuarantineReport), ConfigError> {
        if !self.config_path.exists() {
            return Ok((ConfigRoot::default(), QuarantineReport::default()));
        }
        let meta = std::fs::metadata(&self.config_path)?;
        if meta.len() > MAX_CONFIG_BYTES {
            return Err(ConfigError::FileTooLarge {
                size: meta.len(),
                max: MAX_CONFIG_BYTES,
            });
        }
        let raw = std::fs::read_to_string(&self.config_path)?;
        let (cfg, report) = parse_and_quarantine(&raw)?;
        if !report.is_empty() {
            write_quarantine_file(&self.quarantine_path, &report)?;
        }
        Ok((cfg, report))
    }

    /// Atomically writes `config` to `config.toml` via a sibling `NamedTempFile` and `persist`.
    pub fn save_atomic(&self, config: &ConfigRoot) -> Result<(), ConfigError> {
        let parent = self
            .config_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        std::fs::create_dir_all(parent)?;
        let payload = toml::to_string_pretty(config)?;
        let mut tmp = NamedTempFile::new_in(parent)?;
        tmp.write_all(payload.as_bytes())?;
        tmp.as_file().sync_all()?;
        tmp.persist(&self.config_path).map_err(|err| err.error)?;
        Ok(())
    }

    /// Starts a `notify` watcher on the config directory, sending `()` when `config.toml` changes.
    pub fn watch(&self, tx: mpsc::Sender<()>) -> Result<RecommendedWatcher, ConfigError> {
        let target_name = self.config_path.file_name().map(|n| n.to_os_string());
        let watch_dir = self
            .config_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf();

        let mut watcher =
            notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
                if let Ok(event) = res
                    && matches!(event.kind, EventKind::Modify(_) | EventKind::Create(_))
                {
                    let matches_target = target_name.as_ref().is_some_and(|name| {
                        event
                            .paths
                            .iter()
                            .any(|p| p.file_name() == Some(name.as_os_str()))
                    });
                    if matches_target {
                        let _ = tx.send(());
                    }
                }
            })?;

        if watch_dir.exists() {
            watcher.watch(&watch_dir, RecursiveMode::NonRecursive)?;
        }
        Ok(watcher)
    }
}

#[cfg(test)]
mod tests {
    use super::ConfigStore;

    #[test]
    fn config_toml_lifecycle_create_update_and_parse() -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("config.toml");
        let store = ConfigStore::from_path(&path);

        // 1. Missing file returns defaults and does not auto-create config.toml.
        let (mut cfg, report) = store.load_or_default()?;
        assert!(!path.exists());
        assert!(report.is_empty());
        assert_eq!(cfg.bar.position, "bottom");

        // 2. Saving & updating settings writes and reflects changes in config.toml.
        cfg.bar.position = "top".to_string();
        cfg.osd.hide_delay = 3500;
        cfg.appearance.font.body.family = "Inter".to_string();
        store.save_atomic(&cfg)?;
        assert!(path.exists());

        let raw = std::fs::read_to_string(&path)?;
        assert!(raw.contains("position = \"top\""));
        assert!(raw.contains("hide_delay = 3500"));
        assert!(raw.contains("family = \"Inter\""));

        // 3. Reloading parses the updated TOML values accurately with zero quarantine.
        let (reloaded, reload_report) = store.load_or_default()?;
        assert!(reload_report.is_empty());
        assert_eq!(reloaded.bar.position, "top");
        assert_eq!(reloaded.osd.hide_delay, 3500);
        assert_eq!(reloaded.appearance.font.body.family, "Inter");
        Ok(())
    }
}
