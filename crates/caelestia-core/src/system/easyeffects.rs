//! EasyEffects preset query/load client without `bash -c`.

use std::process::Command;

use crate::CoreError;

/// Direct `easyeffects` CLI wrapper (zero shell invocation).
pub struct EasyEffectsClient;

impl EasyEffectsClient {
    /// Parses `easyeffects --presets` output lines into preset names.
    #[must_use]
    pub fn parse_presets_output(raw: &str) -> Vec<String> {
        raw.lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with("Output") && !l.starts_with("Input"))
            .map(str::to_string)
            .collect()
    }

    /// Loads a named EasyEffects preset after validating against control/shell metacharacters.
    pub fn load_preset(name: &str) -> Result<(), CoreError> {
        if name.is_empty()
            || name.len() > 128
            || name
                .chars()
                .any(|c| c.is_control() || c == '/' || c == '\\')
        {
            return Err(CoreError::Security(format!("invalid preset name: {name}")));
        }
        let status = Command::new("easyeffects").arg("-l").arg(name).status()?;
        if !status.success() {
            return Err(CoreError::Io(std::io::Error::other(format!(
                "easyeffects exited with {status}"
            ))));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_presets_and_rejects_bad_names() {
        let presets =
            EasyEffectsClient::parse_presets_output("Output Presets:\nLoudness\nBassBoost\n");
        assert_eq!(presets, vec!["Loudness", "BassBoost"]);
        assert!(EasyEffectsClient::load_preset("../bad").is_err());
    }
}
