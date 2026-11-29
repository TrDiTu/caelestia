//! KDE KUriFilter web search shortcut configuration (`kreadconfig6`/`kwriteconfig6` + D-Bus).

use std::process::Command;

use zbus::Connection;

use crate::CoreError;

/// Manages KDE's `kuriikwsfilterrc` default web shortcut without `bash -c`.
pub struct WebSearchConfig;

impl WebSearchConfig {
    /// Reads the default web shortcut key from `kuriikwsfilterrc`.
    pub fn default_shortcut() -> Result<String, CoreError> {
        let out = Command::new("kreadconfig6")
            .args([
                "--file",
                "kuriikwsfilterrc",
                "--group",
                "General",
                "--key",
                "DefaultWebShortcut",
            ])
            .output()?;
        if !out.status.success() {
            return Err(CoreError::Io(std::io::Error::other("kreadconfig6 failed")));
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    }

    /// Sets the default web shortcut ID and notifies KUriFilter over session D-Bus.
    pub async fn set_default_shortcut(id: &str) -> Result<(), CoreError> {
        if id.is_empty()
            || !id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            return Err(CoreError::Security(format!(
                "invalid search provider id: {id}"
            )));
        }
        let status = Command::new("kwriteconfig6")
            .args([
                "--file",
                "kuriikwsfilterrc",
                "--group",
                "General",
                "--key",
                "DefaultWebShortcut",
                id,
            ])
            .status()?;
        if !status.success() {
            return Err(CoreError::Io(std::io::Error::other("kwriteconfig6 failed")));
        }
        let conn = Connection::session().await?;
        conn.emit_signal(
            None::<&str>,
            "/",
            "org.kde.KUriFilterPlugin",
            "configure",
            &(),
        )
        .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn rejects_shell_metacharacters_in_provider_id() {
        assert!(
            WebSearchConfig::set_default_shortcut("duck;rm")
                .await
                .is_err()
        );
    }
}
