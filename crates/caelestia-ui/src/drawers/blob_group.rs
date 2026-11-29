//! `BlobGroup` + `BlobInvertedRect` + `BlobRect` layout builder feeding `blob_group.wgsl`.

use iced_core::Color;

use crate::drawers::panels::{PanelRegion, PanelsLayout};
use crate::shaders::{BlobGroupUniforms, BlobRectUniform, MAX_BLOB_RECTS};

/// Screen border frame parameters (`BlobInvertedRect` in `ContentWindow.qml`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BlobInvertedRectSpec {
    pub enabled: bool,
    pub border_left: f32,
    pub border_right: f32,
    pub border_top: f32,
    pub border_bottom: f32,
    pub border_rounding: f32,
    pub overview_vertical_offset: f32,
    pub sdf_border_offset: f32,
}

/// Single merged panel/island rectangle (`BlobRect` in `ContentWindow.qml`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BlobRectSpec {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub radii: [f32; 4],
    pub deform: f32,
}

/// Complete `BlobGroup` scene description (`ContentWindow.qml`).
#[derive(Debug, Clone, PartialEq)]
pub struct BlobGroupLayout {
    pub screen_width: f32,
    pub screen_height: f32,
    pub smoothing: f32,
    pub color: Color,
    pub inverted: BlobInvertedRectSpec,
    pub rects: Vec<BlobRectSpec>,
}

impl BlobGroupLayout {
    /// Builds a `BlobGroupLayout` from `PanelsLayout` + `BlobInvertedRectSpec`.
    #[must_use]
    pub fn from_panels(
        panels: &PanelsLayout,
        color: Color,
        smoothing: f32,
        inverted: BlobInvertedRectSpec,
        island_bar: Option<BlobRectSpec>,
        dock_rect: Option<BlobRectSpec>,
    ) -> Self {
        let mut rects = Vec::with_capacity(MAX_BLOB_RECTS);
        if let Some(b) = island_bar {
            rects.push(b);
        }
        if let Some(d) = dock_rect {
            rects.push(d);
        }
        let push_panel = |out: &mut Vec<BlobRectSpec>, p: &PanelRegion| {
            if out.len() < MAX_BLOB_RECTS
                && p.visible
                && p.is_open()
                && p.width > 0.0
                && p.height > 0.0
            {
                out.push(BlobRectSpec {
                    x: panels.left_margin + p.x,
                    y: panels.top_margin + p.y,
                    width: p.width,
                    height: p.height,
                    radii: [p.radius; 4],
                    deform: p.deform_scale,
                });
            }
        };
        for p in [
            &panels.dashboard,
            &panels.launcher,
            &panels.session,
            &panels.sidebar,
            &panels.osd,
            &panels.notifications,
            &panels.utilities,
            &panels.popouts,
        ] {
            push_panel(&mut rects, p);
        }
        Self {
            screen_width: panels.screen_width,
            screen_height: panels.screen_height,
            smoothing,
            color,
            inverted,
            rects,
        }
    }

    /// Packs this layout into fixed-size `BlobGroupUniforms` (zero heap allocations).
    #[must_use]
    pub fn to_uniforms(&self) -> BlobGroupUniforms {
        let mut rects = [BlobRectUniform {
            bounds: [0.0; 4],
            radii: [0.0; 4],
            deform: [0.0; 4],
        }; MAX_BLOB_RECTS];

        let count = self.rects.len().min(MAX_BLOB_RECTS);
        for (dst, src) in rects.iter_mut().zip(self.rects.iter().take(count)) {
            *dst = BlobRectUniform {
                bounds: [src.x, src.y, src.width, src.height],
                radii: src.radii,
                deform: [src.deform, 0.0, 0.0, 0.0],
            };
        }

        BlobGroupUniforms {
            screen_size: [self.screen_width, self.screen_height],
            smoothing: self.smoothing,
            rect_count: count as u32,
            color: [self.color.r, self.color.g, self.color.b, self.color.a],
            inverted_borders: [
                self.inverted.border_left,
                self.inverted.border_right,
                self.inverted.border_top,
                self.inverted.border_bottom,
            ],
            inverted_params: [
                self.inverted.border_rounding,
                if self.inverted.enabled { 1.0 } else { 0.0 },
                self.inverted.overview_vertical_offset,
                self.inverted.sdf_border_offset,
            ],
            rects,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_uniforms_with_fixed_16_slot_cap() {
        let panels = PanelsLayout {
            screen_width: 1920.0,
            screen_height: 1080.0,
            dashboard: PanelRegion {
                x: 400.0,
                y: 0.0,
                width: 920.0,
                height: 430.0,
                offset_scale: 0.0,
                visible: true,
                radius: 24.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let layout = BlobGroupLayout::from_panels(
            &panels,
            Color::BLACK,
            32.0,
            BlobInvertedRectSpec {
                enabled: true,
                border_left: 8.0,
                border_right: 8.0,
                border_top: 40.0,
                border_bottom: 8.0,
                border_rounding: 16.0,
                ..Default::default()
            },
            None,
            None,
        );
        let u = layout.to_uniforms();
        assert_eq!(u.rect_count, 1);
        assert!((u.inverted_params[1] - 1.0).abs() < 0.01);
        assert_eq!(std::mem::size_of::<BlobGroupUniforms>(), 832);
    }
}
