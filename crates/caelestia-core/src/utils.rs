//! Core file, hashing, and desktop-entry utilities matching `CUtils`.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;

use sha2::{Digest, Sha256};
use tempfile::NamedTempFile;

use crate::CoreError;

const HASH_BUF_BYTES: usize = 64 * 1024;

/// Streams a file in 64 KiB chunks and returns its lowercase hex SHA-256 digest.
pub fn sha256_file(path: &Path) -> Result<String, CoreError> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; HASH_BUF_BYTES];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

/// Copies `source` to `target`, creating parent directories when needed.
pub fn copy_file(source: &Path, target: &Path, overwrite: bool) -> Result<(), CoreError> {
    if !overwrite && target.exists() {
        return Err(CoreError::InvalidInput(
            "target file already exists and overwrite=false".into(),
        ));
    }
    if let Some(parent) = target.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    fs::copy(source, target)?;
    Ok(())
}

/// Deletes a file if it exists, returning `true` if removed.
pub fn delete_file(path: &Path) -> Result<bool, CoreError> {
    if !path.exists() {
        return Ok(false);
    }
    fs::remove_file(path)?;
    Ok(true)
}

/// Updates or inserts `key=value` inside the `[Desktop Entry]` section atomically.
pub fn set_desktop_entry_key(path: &Path, key: &str, value: &str) -> Result<(), CoreError> {
    if key.contains('\n') || key.contains('=') || value.contains('\n') {
        return Err(CoreError::InvalidInput(
            "desktop entry key/value contains invalid newline or '='".into(),
        ));
    }
    let raw = fs::read_to_string(path)?;
    let mut out = Vec::new();
    let mut in_section = false;
    let mut updated = false;

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if in_section && !updated {
                out.push(format!("{key}={value}"));
                updated = true;
            }
            in_section = trimmed == "[Desktop Entry]";
            out.push(line.to_string());
            continue;
        }
        if in_section
            && let Some((k, _)) = trimmed.split_once('=')
            && k.trim() == key
        {
            out.push(format!("{key}={value}"));
            updated = true;
            continue;
        }
        out.push(line.to_string());
    }

    if in_section && !updated {
        out.push(format!("{key}={value}"));
    } else if !updated {
        out.push("[Desktop Entry]".to_string());
        out.push(format!("{key}={value}"));
    }

    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| CoreError::InvalidInput("invalid desktop entry path".into()))?;
    let mut tmp = NamedTempFile::new_in(parent)?;
    let body = format!("{}\n", out.join("\n"));
    tmp.write_all(body.as_bytes())?;
    tmp.as_file().sync_all()?;
    tmp.persist(path).map_err(|e| CoreError::Io(e.error))?;
    Ok(())
}

/// Clamps a value to `[min, max]`.
#[must_use]
pub fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.clamp(min, max)
}
