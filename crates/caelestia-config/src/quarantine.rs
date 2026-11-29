//! Corrupt/unknown key quarantine for `shell.json`, mirroring `Settings/quarantine.cpp`.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ConfigError;
use crate::schema::{ConfigRoot, KNOWN_ROOT_KEYS};

/// Report of keys or sections quarantined during `shell.json` parsing.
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

/// Parses `raw_json` into [`ConfigRoot`], moving unknown root keys or malformed sections
/// into [`QuarantineReport`] instead of failing startup.
pub fn parse_and_quarantine(raw_json: &str) -> Result<(ConfigRoot, QuarantineReport), ConfigError> {
    let parsed: Value = serde_json::from_str(raw_json)?;
    let Value::Object(mut obj) = parsed else {
        let mut report = QuarantineReport::default();
        report.invalid_sections.insert("$root".to_string(), parsed);
        return Ok((ConfigRoot::default(), report));
    };

    let mut report = QuarantineReport::default();
    let unknown_keys: Vec<String> = obj
        .keys()
        .filter(|k| !KNOWN_ROOT_KEYS.contains(&k.as_str()))
        .cloned()
        .collect();

    for k in unknown_keys {
        if let Some(val) = obj.remove(&k) {
            report.unknown_root_keys.insert(k, val);
        }
    }

    // Attempt full deserialization; if a typed section fails, quarantine only the bad section.
    let sanitized = Value::Object(obj.clone());
    match serde_json::from_value::<ConfigRoot>(sanitized) {
        Ok(cfg) => Ok((cfg, report)),
        Err(_) => {
            let keys: Vec<String> = obj.keys().cloned().collect();
            for key in keys {
                let mut probe = serde_json::Map::new();
                if let Some(val) = obj.get(&key) {
                    probe.insert(key.clone(), val.clone());
                    if serde_json::from_value::<ConfigRoot>(Value::Object(probe)).is_err()
                        && let Some(bad) = obj.remove(&key)
                    {
                        report.invalid_sections.insert(key, bad);
                    }
                }
            }
            let cfg = serde_json::from_value::<ConfigRoot>(Value::Object(obj))?;
            Ok((cfg, report))
        }
    }
}

/// Writes non-empty quarantine entries next to `shell.json` (`shell.quarantine.json`).
pub fn write_quarantine_file(
    quarantine_path: &Path,
    report: &QuarantineReport,
) -> Result<(), ConfigError> {
    if report.is_empty() {
        return Ok(());
    }
    if let Some(parent) = quarantine_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(report)?;
    std::fs::write(quarantine_path, json)?;
    Ok(())
}
