//! Motion timing, color interpolation, and lazy visibility helpers (`Wave 1`).

use iced_core::{Color, Element};
use iced_wgpu::Renderer;
use iced_widget::Space;

/// Duration & cubic-bezier easing descriptor (`Anim.qml`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimSpec {
    pub duration_ms: u64,
    pub bezier: [f32; 4],
}

impl Default for AnimSpec {
    fn default() -> Self {
        Self {
            duration_ms: 200,
            bezier: [0.2, 0.0, 0.0, 1.0],
        }
    }
}

/// Linear RGBA color interpolation helper (`CAnim.qml`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorAnim {
    pub spec: AnimSpec,
}

impl ColorAnim {
    #[must_use]
    pub fn lerp(from: Color, to: Color, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        Color {
            r: from.r + (to.r - from.r) * t,
            g: from.g + (to.g - from.g) * t,
            b: from.b + (to.b - from.b) * t,
            a: from.a + (to.a - from.a) * t,
        }
    }
}

/// Spring/anchor layout offset helper (`AnchorAnim.qml`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SpringOffset {
    pub x: f32,
    pub y: f32,
}

impl SpringOffset {
    #[must_use]
    pub fn lerp(from: Self, to: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self {
            x: from.x + (to.x - from.x) * t,
            y: from.y + (to.y - from.y) * t,
        }
    }
}

/// Lazily mounts `build()` only when `visible` is true (`AnimLoader.qml`).
pub fn lazy_animated<'a, M: 'a>(
    visible: bool,
    build: impl FnOnce() -> Element<'a, M, iced_core::Theme, Renderer>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    if visible {
        build()
    } else {
        Space::new().into()
    }
}
