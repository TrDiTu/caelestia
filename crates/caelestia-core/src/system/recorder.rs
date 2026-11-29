//! Screen recorder status monitor (`gpu-screen-recorder`) without shell wrappers.

use std::path::{Path, PathBuf};

use sysinfo::System;

use crate::CoreError;

/// Current screen-recording status.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecorderSnapshot {
    pub active: bool,
    pub recording_path: Option<PathBuf>,
}

/// Reads `gpu-screen-recorder` status via `/proc` (`sysinfo`) and canonicalized state path.
pub struct RecorderState;

impl RecorderState {
    /// Default state file path under `$XDG_STATE_HOME/caelestia/record/current_recording_path`.
    pub fn default_state_file() -> Result<PathBuf, CoreError> {
        let base = dirs::state_dir().ok_or(CoreError::MissingEnv("XDG_STATE_HOME"))?;
        Ok(base.join("caelestia/record/current_recording_path"))
    }

    /// Reads and validates a recording path inside `allowed_base`.
    pub fn validate_recording_path(
        raw_path: &str,
        allowed_base: &Path,
    ) -> Result<PathBuf, CoreError> {
        let trimmed = raw_path.trim();
        if trimmed.is_empty() || trimmed.contains('\0') {
            return Err(CoreError::InvalidInput(
                "empty or NUL recording path".into(),
            ));
        }
        let cand = Path::new(trimmed).canonicalize()?;
        let base = allowed_base.canonicalize()?;
        if !cand.starts_with(&base) {
            return Err(CoreError::Security(format!(
                "recording path escapes allowed dir: {}",
                cand.display()
            )));
        }
        Ok(cand)
    }

    /// Checks whether `gpu-screen-recorder` is running and its active file exists.
    #[must_use]
    pub fn snapshot(state_file: Option<&Path>, allowed_base: Option<&Path>) -> RecorderSnapshot {
        let mut sys = System::new();
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        let running = sys
            .processes()
            .values()
            .any(|p| p.name().to_string_lossy().contains("gpu-screen-recorder"));
        if !running {
            return RecorderSnapshot::default();
        }
        let rec_path = state_file
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|raw| match allowed_base {
                Some(base) => Self::validate_recording_path(&raw, base).ok(),
                None => {
                    let p = PathBuf::from(raw.trim());
                    p.is_file().then_some(p)
                }
            });
        RecorderSnapshot {
            active: rec_path.is_some(),
            recording_path: rec_path,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_traversal_recording_path() -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        let outside = tempfile::tempdir()?;
        let file = outside.path().join("leak.mp4");
        std::fs::write(&file, b"")?;
        let res = RecorderState::validate_recording_path(&file.to_string_lossy(), dir.path());
        assert!(res.is_err());
        Ok(())
    }
}
