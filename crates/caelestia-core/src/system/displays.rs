//! Display configuration manager (`kscreen-doctor -j`) without shell wrappers.

use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::CoreError;

/// Display output mode descriptor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DisplayMode {
    pub id: String,
    pub width: u32,
    pub height: u32,
    pub refresh_hz: f32,
}

/// Display output state parsed from `kscreen-doctor -j`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DisplayOutput {
    pub name: String,
    pub enabled: bool,
    pub primary: bool,
    pub scale: f32,
    pub x: i32,
    pub y: i32,
    pub current_mode_id: Option<String>,
    pub modes: Vec<DisplayMode>,
}

/// Pure-Rust `kscreen-doctor` JSON reader and validated argument builder.
pub struct DisplayManager;

impl DisplayManager {
    /// Parses `kscreen-doctor -j` JSON output into typed `DisplayOutput` entries.
    pub fn parse_kscreen_json(raw: &str) -> Result<Vec<DisplayOutput>, CoreError> {
        let root: serde_json::Value = serde_json::from_str(raw)?;
        let outputs = root
            .get("outputs")
            .and_then(|v| v.as_array())
            .ok_or_else(|| CoreError::InvalidInput("missing kscreen outputs array".into()))?;

        let mut out = Vec::with_capacity(outputs.len());
        for item in outputs {
            let name = item
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string();
            if name.is_empty() {
                continue;
            }
            let enabled = item
                .get("enabled")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let primary = item
                .get("priority")
                .and_then(|v| v.as_u64())
                .is_some_and(|p| p == 1);
            let scale = item.get("scale").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
            let pos = item.get("pos");
            let x = pos
                .and_then(|p| p.get("x"))
                .and_then(|v| v.as_i64())
                .unwrap_or(0) as i32;
            let y = pos
                .and_then(|p| p.get("y"))
                .and_then(|v| v.as_i64())
                .unwrap_or(0) as i32;
            let current_mode_id = item
                .get("currentModeId")
                .and_then(|v| v.as_str())
                .map(str::to_string);

            let modes = item
                .get("modes")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|m| {
                            let id = m.get("id")?.as_str()?.to_string();
                            let size = m.get("size")?;
                            let width = size.get("width")?.as_u64()? as u32;
                            let height = size.get("height")?.as_u64()? as u32;
                            let refresh_hz =
                                m.get("refreshRate")
                                    .and_then(|v| v.as_f64())
                                    .unwrap_or(60.0) as f32;
                            Some(DisplayMode {
                                id,
                                width,
                                height,
                                refresh_hz,
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();

            out.push(DisplayOutput {
                name,
                enabled,
                primary,
                scale,
                x,
                y,
                current_mode_id,
                modes,
            });
        }
        Ok(out)
    }

    /// Queries live displays by invoking `kscreen-doctor -j` directly.
    pub fn query_live() -> Result<Vec<DisplayOutput>, CoreError> {
        let out = Command::new("kscreen-doctor").arg("-j").output()?;
        if !out.status.success() {
            return Err(CoreError::Io(std::io::Error::other(format!(
                "kscreen-doctor exited with {}",
                out.status
            ))));
        }
        let text = String::from_utf8_lossy(&out.stdout);
        Self::parse_kscreen_json(&text)
    }

    /// Builds validated `kscreen-doctor` arguments for applying scale & position.
    pub fn build_apply_args(
        output_name: &str,
        scale: f32,
        x: i32,
        y: i32,
    ) -> Result<Vec<String>, CoreError> {
        if output_name.is_empty()
            || !output_name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(CoreError::Security(format!(
                "invalid output name: {output_name}"
            )));
        }
        if !scale.is_finite() || !(0.5..=4.0).contains(&scale) {
            return Err(CoreError::InvalidInput(format!("invalid scale: {scale}")));
        }
        Ok(vec![
            format!("output.{output_name}.scale.{scale:.2}"),
            format!("output.{output_name}.position.{x},{y}"),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_kscreen_json_and_rejects_bad_output_names() {
        let sample = r#"{"outputs":[{"name":"DP-1","enabled":true,"priority":1,"scale":1.25,"pos":{"x":0,"y":0},"currentModeId":"1","modes":[{"id":"1","size":{"width":2560,"height":1440},"refreshRate":144.0}]}]}"#;
        let parsed = DisplayManager::parse_kscreen_json(sample).ok();
        assert_eq!(parsed.as_ref().map(Vec::len), Some(1));
        assert!(DisplayManager::build_apply_args("DP-1", 1.25, 0, 0).is_ok());
        assert!(DisplayManager::build_apply_args("DP-1; rm -rf /", 1.0, 0, 0).is_err());
    }
}
