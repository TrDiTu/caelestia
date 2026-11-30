//! `BlobGroup` WGSL uniform packing (`blob_group.wgsl`).

use iced_core::Color;

use crate::shaders::{BlobGroupUniforms, BlobRectUniform, MAX_BLOB_RECTS};

use super::{BlobInvertedRectSpec, DrawerRegistry, RegistryScreenContext};

impl DrawerRegistry {
    /// Packs up to `MAX_BLOB_RECTS` (`16`) open enabled drawers into fixed-size `BlobGroupUniforms`.
    #[must_use]
    pub fn to_blob_uniforms(
        &self,
        screen_name: &str,
        ctx: &RegistryScreenContext,
        color: Color,
        smoothing: f32,
        inverted: BlobInvertedRectSpec,
    ) -> BlobGroupUniforms {
        let mut rects = [BlobRectUniform {
            bounds: [0.0; 4],
            radii: [0.0; 4],
            deform: [0.0; 4],
        }; MAX_BLOB_RECTS];
        let mut count = 0usize;

        if let Some(map) = self.screens.get(screen_name) {
            for desc in &self.descriptors {
                if count >= MAX_BLOB_RECTS {
                    break;
                }
                if !desc.enabled || !desc.participates_in_blob_group {
                    continue;
                }
                if let Some(st) = map.get(&desc.id) {
                    let r = &st.region;
                    if r.visible && r.is_open() && r.width > 0.0 && r.height > 0.0 {
                        rects[count] = BlobRectUniform {
                            bounds: [
                                ctx.left_margin + r.x,
                                ctx.top_margin + r.y,
                                r.width,
                                r.height,
                            ],
                            radii: [r.radius; 4],
                            deform: [r.deform_scale, 0.0, 0.0, 0.0],
                        };
                        count += 1;
                    }
                }
            }
        }

        BlobGroupUniforms {
            screen_size: [ctx.win_width, ctx.win_height],
            smoothing,
            rect_count: count as u32,
            color: [color.r, color.g, color.b, color.a],
            inverted_borders: [
                inverted.border_left,
                inverted.border_right,
                inverted.border_top,
                inverted.border_bottom,
            ],
            inverted_params: [
                inverted.border_rounding,
                if inverted.enabled { 1.0 } else { 0.0 },
                inverted.overview_vertical_offset,
                inverted.sdf_border_offset,
            ],
            rects,
        }
    }
}
