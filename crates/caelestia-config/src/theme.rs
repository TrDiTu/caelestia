//! Material 3 color palette (`scheme.json`) and design tokens (`Tokens`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::ConfigError;
use crate::schema::AppearanceConfig;

/// Color scheme metadata and Material 3 palette loaded from `~/.local/state/caelestia/scheme.json`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Scheme {
    pub name: String,
    pub flavour: String,
    pub variant: String,
    pub mode: String,
    pub intensity: f64,
    pub colours: M3Palette,
}

impl Default for Scheme {
    fn default() -> Self {
        Self::fallback_dark()
    }
}

impl Scheme {
    /// Returns the default dark Material 3 scheme used when `scheme.json` is absent or invalid.
    #[must_use]
    pub fn fallback_dark() -> Self {
        Self {
            name: "dynamic".to_string(),
            flavour: "default".to_string(),
            variant: "tonalspot".to_string(),
            mode: "dark".to_string(),
            intensity: 1.0,
            colours: M3Palette::default(),
        }
    }

    /// Resolves `~/.local/state/caelestia/scheme.json`.
    pub fn default_state_path() -> Result<PathBuf, ConfigError> {
        let base = dirs::state_dir().ok_or(ConfigError::MissingXdgDir("XDG_STATE_HOME"))?;
        Ok(base.join("caelestia").join("scheme.json"))
    }

    /// Loads `scheme.json`, falling back to [`Scheme::fallback_dark`] if missing.
    pub fn load_or_default(path: &Path) -> Result<Self, ConfigError> {
        if !path.exists() {
            return Ok(Self::fallback_dark());
        }
        let raw = std::fs::read_to_string(path)?;
        Ok(serde_json::from_str(&raw)?)
    }
}

/// Material 3 palette hex strings (6-digit RGB hex without `#`, matching `scheme.json`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct M3Palette {
    pub background: String,
    #[serde(rename = "onBackground")]
    pub on_background: String,
    pub surface: String,
    #[serde(rename = "surfaceDim")]
    pub surface_dim: String,
    #[serde(rename = "surfaceBright")]
    pub surface_bright: String,
    #[serde(rename = "surfaceContainerLowest")]
    pub surface_container_lowest: String,
    #[serde(rename = "surfaceContainerLow")]
    pub surface_container_low: String,
    #[serde(rename = "surfaceContainer")]
    pub surface_container: String,
    #[serde(rename = "surfaceContainerHigh")]
    pub surface_container_high: String,
    #[serde(rename = "surfaceContainerHighest")]
    pub surface_container_highest: String,
    #[serde(rename = "onSurface")]
    pub on_surface: String,
    #[serde(rename = "surfaceVariant")]
    pub surface_variant: String,
    #[serde(rename = "onSurfaceVariant")]
    pub on_surface_variant: String,
    #[serde(rename = "inverseSurface")]
    pub inverse_surface: String,
    #[serde(rename = "inverseOnSurface")]
    pub inverse_on_surface: String,
    pub outline: String,
    #[serde(rename = "outlineVariant")]
    pub outline_variant: String,
    pub shadow: String,
    pub scrim: String,
    #[serde(rename = "surfaceTint")]
    pub surface_tint: String,
    pub primary: String,
    #[serde(rename = "onPrimary")]
    pub on_primary: String,
    #[serde(rename = "primaryContainer")]
    pub primary_container: String,
    #[serde(rename = "onPrimaryContainer")]
    pub on_primary_container: String,
    #[serde(rename = "inversePrimary")]
    pub inverse_primary: String,
    pub secondary: String,
    #[serde(rename = "onSecondary")]
    pub on_secondary: String,
    #[serde(rename = "secondaryContainer")]
    pub secondary_container: String,
    #[serde(rename = "onSecondaryContainer")]
    pub on_secondary_container: String,
    pub tertiary: String,
    #[serde(rename = "onTertiary")]
    pub on_tertiary: String,
    #[serde(rename = "tertiaryContainer")]
    pub tertiary_container: String,
    #[serde(rename = "onTertiaryContainer")]
    pub on_tertiary_container: String,
    pub error: String,
    #[serde(rename = "onError")]
    pub on_error: String,
    #[serde(rename = "errorContainer")]
    pub error_container: String,
    #[serde(rename = "onErrorContainer")]
    pub on_error_container: String,
    pub success: String,
    #[serde(rename = "onSuccess")]
    pub on_success: String,
    #[serde(rename = "successContainer")]
    pub success_container: String,
    #[serde(rename = "onSuccessContainer")]
    pub on_success_container: String,
    pub text: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, String>,
}

impl Default for M3Palette {
    fn default() -> Self {
        Self {
            background: "1a1110".into(),
            on_background: "f1dfdb".into(),
            surface: "1a1110".into(),
            surface_dim: "1a1110".into(),
            surface_bright: "423734".into(),
            surface_container_lowest: "140c0a".into(),
            surface_container_low: "231917".into(),
            surface_container: "271d1b".into(),
            surface_container_high: "322826".into(),
            surface_container_highest: "3d3230".into(),
            on_surface: "f1dfdb".into(),
            surface_variant: "534340".into(),
            on_surface_variant: "d8c2bd".into(),
            inverse_surface: "f1dfdb".into(),
            inverse_on_surface: "392e2c".into(),
            outline: "a08c88".into(),
            outline_variant: "534340".into(),
            shadow: "000000".into(),
            scrim: "000000".into(),
            surface_tint: "ffb4a5".into(),
            primary: "ffb4a5".into(),
            on_primary: "561f13".into(),
            primary_container: "733427".into(),
            on_primary_container: "ffdad3".into(),
            inverse_primary: "904b3d".into(),
            secondary: "e7bdb4".into(),
            on_secondary: "442a24".into(),
            secondary_container: "5d3f39".into(),
            on_secondary_container: "ffdad3".into(),
            tertiary: "dcc48c".into(),
            on_tertiary: "3d2f04".into(),
            tertiary_container: "554519".into(),
            on_tertiary_container: "f9e0a6".into(),
            error: "ffb4ab".into(),
            on_error: "690005".into(),
            error_container: "93000a".into(),
            on_error_container: "ffdad6".into(),
            success: "b5ccba".into(),
            on_success: "213528".into(),
            success_container: "374b3e".into(),
            on_success_container: "d1e9d6".into(),
            text: "f1dfdb".into(),
            extra: BTreeMap::new(),
        }
    }
}

/// Parses a 6-digit or 8-digit hex string (with optional `#`) into normalized `[r, g, b, a]`.
#[must_use]
pub fn parse_hex_rgba(hex: &str, alpha_override: Option<f32>) -> Option<[f32; 4]> {
    let trimmed = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
    if trimmed.len() != 6 && trimmed.len() != 8 {
        return None;
    }
    let r = u8::from_str_radix(&trimmed[0..2], 16).ok()? as f32 / 255.0;
    let g = u8::from_str_radix(&trimmed[2..4], 16).ok()? as f32 / 255.0;
    let b = u8::from_str_radix(&trimmed[4..6], 16).ok()? as f32 / 255.0;
    let a = if let Some(ov) = alpha_override {
        ov.clamp(0.0, 1.0)
    } else if trimmed.len() == 8 {
        u8::from_str_radix(&trimmed[6..8], 16).ok()? as f32 / 255.0
    } else {
        1.0
    };
    Some([r, g, b, a])
}

/// Design tokens computed from [`AppearanceConfig`], matching `shell/plugin/src/Caelestia/Config/tokens.hpp`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tokens {
    pub padding_extra_small: f32,
    pub padding_small: f32,
    pub padding_medium: f32,
    pub padding_normal: f32,
    pub padding_large: f32,
    pub spacing_extra_small: f32,
    pub spacing_small: f32,
    pub spacing_medium: f32,
    pub spacing_normal: f32,
    pub spacing_large: f32,
    pub rounding_extra_small: f32,
    pub rounding_small: f32,
    pub rounding_medium: f32,
    pub rounding_normal: f32,
    pub rounding_large: f32,
    pub rounding_extra_large: f32,
    pub rounding_full: f32,
    pub font_small: f32,
    pub font_normal: f32,
    pub font_large: f32,
    pub font_title_medium: f32,
    pub font_body_medium: f32,
    pub font_body_small: f32,
    pub bar_inner_width: f32,
    pub notifs_width: f32,
    pub osd_slider_width: f32,
    pub osd_slider_height: f32,
    pub dashboard_weather_width: f32,
    pub dashboard_user_width: f32,
    pub dashboard_datetime_width: f32,
    pub dashboard_media_width: f32,
    pub dashboard_media_progress_sweep: f32,
    pub dashboard_media_progress_thickness: f32,
    pub dashboard_tab_indicator_spacing: f32,
    pub dashboard_resource_size: f32,
}

impl Tokens {
    #[must_use]
    pub fn from_appearance(app: &AppearanceConfig) -> Self {
        let p = app.padding as f32;
        let s = app.spacing as f32;
        let r = app.rounding as f32;
        let f = app.font.scale as f32;
        Self {
            padding_extra_small: 4.0 * p,
            padding_small: 8.0 * p,
            padding_medium: 12.0 * p,
            padding_normal: 12.0 * p,
            padding_large: 16.0 * p,
            spacing_extra_small: 4.0 * s,
            spacing_small: 8.0 * s,
            spacing_medium: 12.0 * s,
            spacing_normal: 12.0 * s,
            spacing_large: 16.0 * s,
            rounding_extra_small: 4.0 * r,
            rounding_small: 8.0 * r,
            rounding_medium: 12.0 * r,
            rounding_normal: 12.0 * r,
            rounding_large: 16.0 * r,
            rounding_extra_large: 28.0 * r,
            rounding_full: 9999.0,
            font_small: 11.0 * f,
            font_normal: 13.0 * f,
            font_large: 18.0 * f,
            font_title_medium: 16.0 * f,
            font_body_medium: 14.0 * f,
            font_body_small: 12.0 * f,
            bar_inner_width: 40.0,
            notifs_width: 430.0,
            osd_slider_width: 30.0,
            osd_slider_height: 150.0,
            dashboard_weather_width: 275.0,
            dashboard_user_width: 400.0,
            dashboard_datetime_width: 110.0,
            dashboard_media_width: 200.0,
            dashboard_media_progress_sweep: 180.0,
            dashboard_media_progress_thickness: 5.0,
            dashboard_tab_indicator_spacing: 5.0,
            dashboard_resource_size: 62.0,
        }
    }
}
