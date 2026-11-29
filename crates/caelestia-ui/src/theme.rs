//! Material 3 (`Scheme` + `Tokens`) adapter to `iced_core::Color` and `iced_core::Theme`.

use caelestia_config::schema::ConfigRoot;
use caelestia_config::theme::{Scheme, Tokens};
use iced_core::Color;
use iced_core::theme::Palette;

/// Live Material 3 palette and design tokens for `iced_core` / `wgpu` rendering.
#[derive(Debug, Clone)]
pub struct UiTheme {
    pub scheme: Scheme,
    pub tokens: Tokens,
}

impl UiTheme {
    #[must_use]
    pub fn from_config(scheme: Scheme, config: &ConfigRoot) -> Self {
        let tokens = Tokens::from_appearance(&config.appearance);
        Self { scheme, tokens }
    }

    #[must_use]
    pub fn fallback() -> Self {
        Self::from_config(Scheme::fallback_dark(), &ConfigRoot::default())
    }

    #[must_use]
    pub fn is_dark(&self) -> bool {
        !self.scheme.mode.eq_ignore_ascii_case("light")
    }

    #[must_use]
    pub fn background(&self) -> Color {
        hex_to_color(&self.scheme.colours.background, 1.0)
            .unwrap_or_else(|| Color::from_rgb8(0x14, 0x12, 0x18))
    }

    #[must_use]
    pub fn surface(&self) -> Color {
        hex_to_color(&self.scheme.colours.surface, 1.0)
            .unwrap_or_else(|| Color::from_rgb8(0x14, 0x12, 0x18))
    }

    #[must_use]
    pub fn surface_container(&self) -> Color {
        hex_to_color(&self.scheme.colours.surface_container, 1.0)
            .unwrap_or_else(|| Color::from_rgb8(0x21, 0x1f, 0x26))
    }

    #[must_use]
    pub fn primary(&self) -> Color {
        hex_to_color(&self.scheme.colours.primary, 1.0)
            .unwrap_or_else(|| Color::from_rgb8(0xd0, 0xbc, 0xff))
    }

    #[must_use]
    pub fn on_surface(&self) -> Color {
        hex_to_color(&self.scheme.colours.on_surface, 1.0)
            .unwrap_or_else(|| Color::from_rgb8(0xe6, 0xe0, 0xe9))
    }

    #[must_use]
    pub fn outline(&self) -> Color {
        hex_to_color(&self.scheme.colours.outline, 1.0)
            .unwrap_or_else(|| Color::from_rgb8(0x93, 0x8f, 0x99))
    }

    #[must_use]
    pub fn error(&self) -> Color {
        hex_to_color(&self.scheme.colours.error, 1.0)
            .unwrap_or_else(|| Color::from_rgb8(0xf2, 0xb8, 0xb5))
    }

    #[must_use]
    pub fn to_iced_theme(&self) -> iced_core::Theme {
        let palette = Palette {
            background: self.surface(),
            text: self.on_surface(),
            primary: self.primary(),
            success: Color::from_rgb8(0x81, 0xc9, 0x95),
            warning: Color::from_rgb8(0xfd, 0xd6, 0x63),
            danger: self.error(),
        };
        iced_core::Theme::custom("Caelestia M3".to_string(), palette)
    }
}

/// Parses a 6-digit hex color (with or without `#`) into `iced_core::Color`.
#[must_use]
pub fn hex_to_color(hex: &str, alpha: f32) -> Option<Color> {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&clean[0..2], 16).ok()?;
    let g = u8::from_str_radix(&clean[2..4], 16).ok()?;
    let b = u8::from_str_radix(&clean[4..6], 16).ok()?;
    Some(Color::from_rgba8(r, g, b, alpha.clamp(0.0, 1.0)))
}
