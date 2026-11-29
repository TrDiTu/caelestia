//! Arch Linux package update checker (`checkupdates` / `pacman -Qu`) without `sh -c`.

use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::CoreError;

const MAX_UPDATE_LINES: usize = 2048;

/// Pending package update entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageUpdate {
    pub name: String,
    pub old_version: String,
    pub new_version: String,
}

/// Parses `checkupdates` output (`pkg old -> new`) directly.
pub struct UpdateChecker;

impl UpdateChecker {
    /// Parses `checkupdates` / `pacman -Qu` lines into `PackageUpdate` entries (capped at `2048`).
    #[must_use]
    pub fn parse_lines(raw: &str) -> Vec<PackageUpdate> {
        raw.lines()
            .take(MAX_UPDATE_LINES)
            .filter_map(|line| {
                let mut parts = line.split_whitespace();
                let name = parts.next()?.to_string();
                let old_version = parts.next()?.to_string();
                let arrow = parts.next()?;
                if arrow != "->" {
                    return None;
                }
                let new_version = parts.next()?.to_string();
                Some(PackageUpdate {
                    name,
                    old_version,
                    new_version,
                })
            })
            .collect()
    }

    /// Runs `checkupdates` directly (`Command::new`) without a shell.
    pub fn check_sync() -> Result<Vec<PackageUpdate>, CoreError> {
        let out = Command::new("checkupdates").output()?;
        // `checkupdates` exits 2 when there are 0 updates.
        if !out.status.success() && out.status.code() != Some(2) {
            return Err(CoreError::Io(std::io::Error::other(format!(
                "checkupdates exited with {}",
                out.status
            ))));
        }
        let text = String::from_utf8_lossy(&out.stdout);
        Ok(Self::parse_lines(&text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_checkupdates_lines() {
        let raw = "linux 6.12.1-1 -> 6.12.2-1\nmesa 24.3.0-1 -> 24.3.1-1\n";
        let updates = UpdateChecker::parse_lines(raw);
        assert_eq!(updates.len(), 2);
        assert_eq!(updates[0].name, "linux");
        assert_eq!(updates[1].new_version, "24.3.1-1");
    }
}
