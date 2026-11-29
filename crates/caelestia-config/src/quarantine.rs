//! Corrupt/unknown key quarantine for `config.toml`, mirroring `Settings/quarantine.cpp`.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;
use toml::Value;

use crate::ConfigError;
use crate::schema::{ConfigRoot, KNOWN_ROOT_KEYS};

/// Report of keys or sections quarantined during `config.toml` parsing.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct QuarantineReport {
    pub unknown_root_keys: BTreeMap<String, Value>,
    pub invalid_sections: BTreeMap<String, Value>,
}

impl QuarantineReport {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.unknown_root_keys.is_empty() && self.invalid_sections.is_empty()
    }
}

/// Parses `raw_toml` into [`ConfigRoot`], moving unknown root keys or malformed sections
/// into [`QuarantineReport`] instead of failing startup.
pub fn parse_and_quarantine(raw_toml: &str) -> Result<(ConfigRoot, QuarantineReport), ConfigError> {
    let parsed: Value = toml::from_str(raw_toml)?;
    let Value::Table(mut table) = parsed else {
        let mut report = QuarantineReport::default();
        report.invalid_sections.insert("$root".to_string(), parsed);
        return Ok((ConfigRoot::default(), report));
    };

    let mut report = QuarantineReport::default();
    let unknown_keys: Vec<String> = table
        .keys()
        .filter(|k| !KNOWN_ROOT_KEYS.contains(&k.as_str()))
        .cloned()
        .collect();

    for k in unknown_keys {
        if let Some(val) = table.remove(&k) {
            report.unknown_root_keys.insert(k, val);
        }
    }

    // Attempt full deserialization; if a typed section fails, quarantine only the bad section.
    let sanitized = Value::Table(table.clone());
    match ConfigRoot::deserialize(sanitized) {
        Ok(cfg) => Ok((cfg, report)),
        Err(_) => {
            let keys: Vec<String> = table.keys().cloned().collect();
            for key in keys {
                let mut probe = toml::map::Map::new();
                if let Some(val) = table.get(&key) {
                    probe.insert(key.clone(), val.clone());
                    if ConfigRoot::deserialize(Value::Table(probe)).is_err()
                        && let Some(bad) = table.remove(&key)
                    {
                        report.invalid_sections.insert(key, bad);
                    }
                }
            }
            let cfg = ConfigRoot::deserialize(Value::Table(table))?;
            Ok((cfg, report))
        }
    }
}

/// Atomically writes non-empty quarantine entries next to `config.toml` (`config.quarantine.toml`).
pub fn write_quarantine_file(
    quarantine_path: &Path,
    report: &QuarantineReport,
) -> Result<(), ConfigError> {
    if report.is_empty() {
        return Ok(());
    }
    let parent = quarantine_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent)?;
    let payload = toml::to_string_pretty(report)?;
    let mut tmp = NamedTempFile::new_in(parent)?;
    tmp.write_all(payload.as_bytes())?;
    tmp.as_file().sync_all()?;
    tmp.persist(quarantine_path).map_err(|err| err.error)?;
    Ok(())
}
