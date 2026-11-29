//! Elevation shadow tokens (`Elevation.qml`, `Wave 1`).

use iced_core::{Shadow, Vector};

use crate::theme::UiTheme;

/// Returns a Material 3 [`Shadow`] for elevation `level` (`0..=5`).
#[must_use]
pub fn m3_shadow(theme: &UiTheme, level: u8) -> Shadow {
    if level == 0 {
        return Shadow::default();
    }
    let clamped = level.min(5) as f32;
    let mut color = theme.shadow_color();
    color.a = (0.14 + clamped * 0.03).min(0.35);
    Shadow {
        color,
        offset: Vector::new(0.0, clamped * 1.5),
        blur_radius: clamped * 4.0,
    }
}
