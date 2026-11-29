//! Material 3 (`Scheme` + `Tokens`) adapter to `iced_core::Color` and `iced_core::Theme`.

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use caelestia_config::schema::ConfigRoot;
use caelestia_config::theme::{M3Palette, Scheme, Tokens};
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
    pub font_icon_family: Option<String>,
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
            font_icon_family: non_empty(&config.appearance.font.icon.family),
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

    fn color_or_default(&self, value: &str, fallback_hex: &str) -> Color {
        hex_to_color(value, 1.0)
            .or_else(|| hex_to_color(fallback_hex, 1.0))
            .unwrap_or(Color::TRANSPARENT)
    }

    #[must_use]
    pub fn background(&self) -> Color {
        self.color_or_default(
            &self.scheme.colours.background,
            &M3Palette::default().background,
        )
    }

    #[must_use]
    pub fn surface(&self) -> Color {
        self.color_or_default(&self.scheme.colours.surface, &M3Palette::default().surface)
    }

    #[must_use]
    pub fn surface_container(&self) -> Color {
        self.color_or_default(
            &self.scheme.colours.surface_container,
            &M3Palette::default().surface_container,
        )
    }

    #[must_use]
    pub fn primary(&self) -> Color {
        self.color_or_default(&self.scheme.colours.primary, &M3Palette::default().primary)
    }

    #[must_use]
    pub fn secondary(&self) -> Color {
        self.color_or_default(
            &self.scheme.colours.secondary,
            &M3Palette::default().secondary,
        )
    }

    #[must_use]
    pub fn on_surface(&self) -> Color {
        self.color_or_default(
            &self.scheme.colours.on_surface,
            &M3Palette::default().on_surface,
        )
    }

    #[must_use]
    pub fn on_surface_variant(&self) -> Color {
        self.color_or_default(
            &self.scheme.colours.on_surface_variant,
            &M3Palette::default().on_surface_variant,
        )
    }

    #[must_use]
    pub fn on_primary(&self) -> Color {
        self.color_or_default(
            &self.scheme.colours.on_primary,
            &M3Palette::default().on_primary,
        )
    }

    #[must_use]
    pub fn secondary_container(&self) -> Color {
        self.color_or_default(
            &self.scheme.colours.secondary_container,
            &M3Palette::default().secondary_container,
        )
    }

    #[must_use]
    pub fn on_secondary_container(&self) -> Color {
        self.color_or_default(
            &self.scheme.colours.on_secondary_container,
            &M3Palette::default().on_secondary_container,
        )
    }

    #[must_use]
    pub fn outline(&self) -> Color {
        self.color_or_default(&self.scheme.colours.outline, &M3Palette::default().outline)
    }

    #[must_use]
    pub fn outline_variant(&self) -> Color {
        self.color_or_default(
            &self.scheme.colours.outline_variant,
            &M3Palette::default().outline_variant,
        )
    }

    #[must_use]
    pub fn surface_container_high(&self) -> Color {
        self.color_or_default(
            &self.scheme.colours.surface_container_high,
            &M3Palette::default().surface_container_high,
        )
    }

    #[must_use]
    pub fn surface_container_highest(&self) -> Color {
        self.color_or_default(
            &self.scheme.colours.surface_container_highest,
            &M3Palette::default().surface_container_highest,
        )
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
    pub fn icon_font(&self) -> Font {
        match self.font_icon_family.as_deref() {
            Some(name) => Font::with_name(intern_font_name(name)),
            None => Font::with_name("Material Symbols Rounded"),
        }
    }

    #[must_use]
    pub fn surface_container_low(&self) -> Color {
        self.color_or_default(
            &self.scheme.colours.surface_container_low,
            &M3Palette::default().surface_container_low,
        )
    }

    #[must_use]
    pub fn primary_container(&self) -> Color {
        self.color_or_default(
            &self.scheme.colours.primary_container,
            &M3Palette::default().primary_container,
        )
    }

    #[must_use]
    pub fn on_primary_container(&self) -> Color {
        self.color_or_default(
            &self.scheme.colours.on_primary_container,
            &M3Palette::default().on_primary_container,
        )
    }

    #[must_use]
    pub fn shadow_color(&self) -> Color {
        self.color_or_default(&self.scheme.colours.shadow, &M3Palette::default().shadow)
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
        self.color_or_default(&self.scheme.colours.error, &M3Palette::default().error)
    }

    #[must_use]
    pub fn success(&self) -> Color {
        self.color_or_default(&self.scheme.colours.success, &M3Palette::default().success)
    }

    #[must_use]
    pub fn tertiary(&self) -> Color {
        self.color_or_default(
            &self.scheme.colours.tertiary,
            &M3Palette::default().tertiary,
        )
    }

    #[must_use]
    pub fn to_iced_theme(&self) -> iced_core::Theme {
        let palette = Palette {
            background: self.surface(),
            text: self.on_surface(),
            primary: self.primary(),
            success: self.success(),
            warning: self.tertiary(),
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
