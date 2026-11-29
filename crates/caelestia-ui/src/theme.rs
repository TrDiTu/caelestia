//! Material 3 (`Scheme` + `Tokens`) adapter to `iced_core::Color` and `iced_core::Theme`.

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use caelestia_config::schema::ConfigRoot;
use caelestia_config::theme::{Scheme, Tokens};
use iced_core::theme::Palette;
use iced_core::{Color, Font};

fn intern_font_name(name: &str) -> &'static str {
    static CACHE: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashSet::new()));
    let Ok(mut guard) = cache.lock() else {
        return "";
    };
    if let Some(&existing) = guard.get(name) {
        return existing;
    }
    let leaked: &'static str = Box::leak(name.to_owned().into_boxed_str());
    guard.insert(leaked);
    leaked
}

/// Converts Qt/CSS typographic points (`pt`) to `iced` logical pixels (`px`) at the given DPI.
#[must_use]
pub const fn pt_to_px_at_dpi(pt: f32, dpi: f32) -> f32 {
    pt * (dpi / 72.0)
}

/// Live Material 3 palette and design tokens for `iced_core` / `wgpu` rendering.
#[derive(Debug, Clone)]
pub struct UiTheme {
    pub scheme: Scheme,
    pub tokens: Tokens,
    pub font_body_family: Option<String>,
    pub font_title_family: Option<String>,
    pub dpi: f32,
}

impl UiTheme {
    #[must_use]
    pub fn from_config(scheme: Scheme, config: &ConfigRoot) -> Self {
        let tokens = Tokens::from_appearance(&config.appearance);
        let non_empty = |s: &str| {
            let t = s.trim();
            (!t.is_empty()).then(|| t.to_string())
        };
        Self {
            scheme,
            tokens,
            font_body_family: non_empty(&config.appearance.font.body.family),
            font_title_family: non_empty(&config.appearance.font.title.family),
            dpi: 96.0,
        }
    }

    #[must_use]
    pub fn with_dpi(mut self, dpi: f32) -> Self {
        if dpi.is_finite() && dpi > 0.0 {
            self.dpi = dpi;
        }
        self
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
    pub fn on_surface_variant(&self) -> Color {
        hex_to_color(&self.scheme.colours.on_surface_variant, 1.0)
            .unwrap_or_else(|| Color::from_rgb8(0xca, 0xc4, 0xd0))
    }

    #[must_use]
    pub fn on_primary(&self) -> Color {
        hex_to_color(&self.scheme.colours.on_primary, 1.0)
            .unwrap_or_else(|| Color::from_rgb8(0x38, 0x1e, 0x72))
    }

    #[must_use]
    pub fn secondary_container(&self) -> Color {
        hex_to_color(&self.scheme.colours.secondary_container, 1.0)
            .unwrap_or_else(|| Color::from_rgb8(0x4a, 0x44, 0x58))
    }

    #[must_use]
    pub fn on_secondary_container(&self) -> Color {
        hex_to_color(&self.scheme.colours.on_secondary_container, 1.0)
            .unwrap_or_else(|| Color::from_rgb8(0xe8, 0xde, 0xf8))
    }

    #[must_use]
    pub fn outline(&self) -> Color {
        hex_to_color(&self.scheme.colours.outline, 1.0)
            .unwrap_or_else(|| Color::from_rgb8(0x93, 0x8f, 0x99))
    }

    #[must_use]
    pub fn outline_variant(&self) -> Color {
        hex_to_color(&self.scheme.colours.outline_variant, 1.0)
            .unwrap_or_else(|| Color::from_rgb8(0x49, 0x45, 0x4f))
    }

    #[must_use]
    pub fn surface_container_high(&self) -> Color {
        hex_to_color(&self.scheme.colours.surface_container_high, 1.0)
            .unwrap_or_else(|| Color::from_rgb8(0x2b, 0x29, 0x30))
    }

    #[must_use]
    pub fn surface_container_highest(&self) -> Color {
        hex_to_color(&self.scheme.colours.surface_container_highest, 1.0)
            .unwrap_or_else(|| Color::from_rgb8(0x36, 0x34, 0x3b))
    }

    #[must_use]
    pub fn sans_font(&self) -> Font {
        match self.font_body_family.as_deref() {
            Some(name) => Font::with_name(intern_font_name(name)),
            None => Font::DEFAULT,
        }
    }

    #[must_use]
    pub fn title_font(&self) -> Font {
        match self
            .font_title_family
            .as_deref()
            .or(self.font_body_family.as_deref())
        {
            Some(name) => Font::with_name(intern_font_name(name)),
            None => Font::DEFAULT,
        }
    }

    #[must_use]
    pub fn title_font(&self) -> Font {
        match self.font_title_family.as_deref().or(self.font_body_family.as_deref()) {
            Some(name) => Font::with_name(intern_font_name(name)),
            None => Font::DEFAULT,
        }
    }

    #[must_use]
    pub fn title_size_px(&self) -> f32 {
        pt_to_px_at_dpi(self.tokens.font_title_medium, self.dpi)
    }

    #[must_use]
    pub fn body_size_px(&self) -> f32 {
        pt_to_px_at_dpi(self.tokens.font_body_medium, self.dpi)
    }

    #[must_use]
    pub fn small_size_px(&self) -> f32 {
        pt_to_px_at_dpi(self.tokens.font_body_small, self.dpi)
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
