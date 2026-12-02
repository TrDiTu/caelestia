//! Material 3 color palette (`scheme.json`) and design tokens (`Tokens`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::ConfigError;
use crate::schema::{AppearanceAnimConfig, AppearanceConfig};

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
    pub motion: MotionTokens,
}

/// Named Material 3 Expressive motion presets matching `Anim.qml` (`Anim.Type`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AnimPreset {
    StandardSmall,
    Standard,
    StandardLarge,
    StandardExtraLarge,
    EmphasizedSmall,
    Emphasized,
    EmphasizedLarge,
    EmphasizedExtraLarge,
    FastSpatial,
    DefaultSpatial,
    SlowSpatial,
    FastEffects,
    DefaultEffects,
    SlowEffects,
}

/// Fixed-capacity `Copy` cubic Bezier spline segments (max 4 segments).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SplineSegments {
    pub data: [[f32; 6]; 4],
    pub len: u8,
}

impl SplineSegments {
    #[must_use]
    pub fn as_slice(&self) -> &[[f32; 6]] {
        &self.data[..usize::from(self.len).min(4)]
    }
}

/// Resolved Material 3 motion tokens (durations + bezier spline segments).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionTokens {
    pub enabled: bool,
    pub scale: f32,
    pub small_ms: u32,
    pub normal_ms: u32,
    pub large_ms: u32,
    pub extra_large_ms: u32,
    pub expressive_fast_spatial_ms: u32,
    pub expressive_default_spatial_ms: u32,
    pub expressive_slow_spatial_ms: u32,
    pub expressive_fast_effects_ms: u32,
    pub expressive_default_effects_ms: u32,
    pub expressive_slow_effects_ms: u32,
    pub emphasized: SplineSegments,
    pub emphasized_accel: SplineSegments,
    pub emphasized_decel: SplineSegments,
    pub standard: SplineSegments,
    pub standard_accel: SplineSegments,
    pub standard_decel: SplineSegments,
    pub expressive_fast_spatial: SplineSegments,
    pub expressive_default_spatial: SplineSegments,
    pub expressive_slow_spatial: SplineSegments,
    pub expressive_fast_effects: SplineSegments,
    pub expressive_default_effects: SplineSegments,
    pub expressive_slow_effects: SplineSegments,
}

fn parse_spline_segments(points: &[f64]) -> SplineSegments {
    let mut data = [[0.2, 0.0, 0.0, 1.0, 1.0, 1.0]; 4];
    let mut len = 0u8;
    for chunk in points.as_chunks::<6>().0.iter().take(4) {
        data[usize::from(len)] = [
            chunk[0] as f32,
            chunk[1] as f32,
            chunk[2] as f32,
            chunk[3] as f32,
            chunk[4] as f32,
            chunk[5] as f32,
        ];
        len += 1;
    }
    if len == 0 {
        len = 1;
    }
    SplineSegments { data, len }
}

impl MotionTokens {
    #[must_use]
    pub fn from_anim(anim: &AppearanceAnimConfig) -> Self {
        let d = &anim.durations;
        let c = &anim.curves;
        Self {
            enabled: anim.enabled,
            scale: d.scale.clamp(0.0, 10.0) as f32,
            small_ms: anim.effective_duration_ms(d.small),
            normal_ms: anim.effective_duration_ms(d.normal),
            large_ms: anim.effective_duration_ms(d.large),
            extra_large_ms: anim.effective_duration_ms(d.extra_large),
            expressive_fast_spatial_ms: anim.effective_duration_ms(d.expressive_fast_spatial),
            expressive_default_spatial_ms: anim.effective_duration_ms(d.expressive_default_spatial),
            expressive_slow_spatial_ms: anim.effective_duration_ms(d.expressive_slow_spatial),
            expressive_fast_effects_ms: anim.effective_duration_ms(d.expressive_fast_effects),
            expressive_default_effects_ms: anim.effective_duration_ms(d.expressive_default_effects),
            expressive_slow_effects_ms: anim.effective_duration_ms(d.expressive_slow_effects),
            emphasized: parse_spline_segments(&c.emphasized),
            emphasized_accel: parse_spline_segments(&c.emphasized_accel),
            emphasized_decel: parse_spline_segments(&c.emphasized_decel),
            standard: parse_spline_segments(&c.standard),
            standard_accel: parse_spline_segments(&c.standard_accel),
            standard_decel: parse_spline_segments(&c.standard_decel),
            expressive_fast_spatial: parse_spline_segments(&c.expressive_fast_spatial),
            expressive_default_spatial: parse_spline_segments(&c.expressive_default_spatial),
            expressive_slow_spatial: parse_spline_segments(&c.expressive_slow_spatial),
            expressive_fast_effects: parse_spline_segments(&c.expressive_fast_effects),
            expressive_default_effects: parse_spline_segments(&c.expressive_default_effects),
            expressive_slow_effects: parse_spline_segments(&c.expressive_slow_effects),
        }
    }

    /// Collapses arbitrary custom duration `ms` to `0` when animations are disabled.
    #[must_use]
    pub fn duration_ms(&self, ms: u32) -> u32 {
        if !self.enabled {
            0
        } else {
            (ms as f32 * self.scale).round().max(0.0) as u32
        }
    }

    /// Resolves `(duration_ms, spline_segments)` for a typed [`AnimPreset`].
    #[must_use]
    pub fn resolve(&self, preset: AnimPreset) -> (u32, &[[f32; 6]]) {
        match preset {
            AnimPreset::StandardSmall => (self.small_ms, self.standard.as_slice()),
            AnimPreset::Standard => (self.normal_ms, self.standard.as_slice()),
            AnimPreset::StandardLarge => (self.large_ms, self.standard.as_slice()),
            AnimPreset::StandardExtraLarge => (self.extra_large_ms, self.standard.as_slice()),
            AnimPreset::EmphasizedSmall => (self.small_ms, self.emphasized.as_slice()),
            AnimPreset::Emphasized => (self.normal_ms, self.emphasized.as_slice()),
            AnimPreset::EmphasizedLarge => (self.large_ms, self.emphasized.as_slice()),
            AnimPreset::EmphasizedExtraLarge => (self.extra_large_ms, self.emphasized.as_slice()),
            AnimPreset::FastSpatial => (
                self.expressive_fast_spatial_ms,
                self.expressive_fast_spatial.as_slice(),
            ),
            AnimPreset::DefaultSpatial => (
                self.expressive_default_spatial_ms,
                self.expressive_default_spatial.as_slice(),
            ),
            AnimPreset::SlowSpatial => (
                self.expressive_slow_spatial_ms,
                self.expressive_slow_spatial.as_slice(),
            ),
            AnimPreset::FastEffects => (
                self.expressive_fast_effects_ms,
                self.expressive_fast_effects.as_slice(),
            ),
            AnimPreset::DefaultEffects => (
                self.expressive_default_effects_ms,
                self.expressive_default_effects.as_slice(),
            ),
            AnimPreset::SlowEffects => (
                self.expressive_slow_effects_ms,
                self.expressive_slow_effects.as_slice(),
            ),
        }
    }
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
            motion: MotionTokens::from_anim(&app.anim),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motion_tokens_respect_disabled_and_scale() {
        let mut anim = AppearanceAnimConfig::default();
        let default_tokens = MotionTokens::from_anim(&anim);
        assert_eq!(default_tokens.resolve(AnimPreset::DefaultSpatial).0, 500);
        assert_eq!(default_tokens.emphasized.len, 2);

        anim.durations.scale = 0.5;
        let scaled = MotionTokens::from_anim(&anim);
        assert_eq!(scaled.resolve(AnimPreset::DefaultSpatial).0, 250);
        assert_eq!(scaled.resolve(AnimPreset::FastEffects).0, 75);

        anim.enabled = false;
        let disabled = MotionTokens::from_anim(&anim);
        assert_eq!(disabled.resolve(AnimPreset::DefaultSpatial).0, 0);
        assert_eq!(disabled.resolve(AnimPreset::SlowEffects).0, 0);
        assert_eq!(disabled.duration_ms(2000), 0);
    }
}
