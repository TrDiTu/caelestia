//! Compositor input-mask (`wl_surface.set_input_region`) and blur-region solver (`Regions.qml`).

use caelestia_wayland::{BlurRect, InputRect};

use super::{DrawerEdge, DrawerRegistry, InputMaskMode, RegistryScreenContext};

impl DrawerRegistry {
    /// Shared edge trigger depth (`Math.max(borderThickness, hoverThickness)`), used by
    /// both `solve_input_mask` and `evaluate_hover` so strips can never drift (`5f86c3e3`).
    #[must_use]
    pub fn edge_extent(ctx: &RegistryScreenContext, hover_thickness: f32) -> f32 {
        let bt = if ctx.bar_is_island {
            0.0
        } else {
            ctx.border_thickness
        };
        bt.max(hover_thickness)
    }

    /// Solves compositor `InputMaskMode` generically across all registered descriptors.
    #[must_use]
    pub fn solve_input_mask(
        &self,
        screen_name: &str,
        ctx: &RegistryScreenContext,
    ) -> InputMaskMode {
        let has_open_overlay = ctx.focus_grab_active
            || self.transient_overlay_open(screen_name)
            || self.descriptors.iter().any(|d| {
                d.pinnable && d.enabled && self.state(screen_name, d.id).is_some_and(|s| s.open)
            });
        let captures_overlay_input = has_open_overlay || ctx.context_popout_open;
        let passthrough = self.sidebar_passthrough(screen_name, ctx.open_dialogs);

        if captures_overlay_input && !passthrough {
            return InputMaskMode::FullScreen;
        }
        if ctx.has_fullscreen {
            return InputMaskMode::Empty;
        }

        let bt = if ctx.bar_is_island {
            0.0
        } else {
            ctx.border_thickness
        };
        let ct = if ctx.bar_is_island {
            0.0
        } else {
            ctx.clamped_border_thickness
        };
        let bar_edge = |edge: &str| -> f32 {
            if ctx.bar_position == edge {
                ctx.bar_clamped_thickness + ctx.bar_island_margin
            } else {
                ct
            }
        };

        let mut rects = Vec::with_capacity(self.descriptors.len() + 6);
        let pad = ctx.drag_mask_padding.max(0.0);
        push_rect(&mut rects, 0.0, 0.0, bar_edge("left") + pad, ctx.win_height);
        push_rect(
            &mut rects,
            ctx.win_width - bar_edge("right") - pad,
            0.0,
            bar_edge("right") + pad,
            ctx.win_height,
        );
        push_rect(&mut rects, 0.0, 0.0, ctx.win_width, bar_edge("top") + pad);
        push_rect(
            &mut rects,
            0.0,
            ctx.win_height - bar_edge("bottom") - pad,
            ctx.win_width,
            bar_edge("bottom") + pad,
        );

        if let Some(map) = self.screens.get(screen_name) {
            for desc in &self.descriptors {
                if !desc.enabled {
                    continue;
                }
                let Some(st) = map.get(&desc.id) else {
                    continue;
                };
                let r = &st.region;
                let shown = r.shown_fraction();
                let hover_ext = if desc.show_on_hover {
                    Self::edge_extent(ctx, desc.hover_thickness)
                } else {
                    0.0
                };
                match desc.edge {
                    DrawerEdge::Top => {
                        let h = r.height * shown + hover_ext;
                        push_rect(&mut rects, ctx.left_margin + r.x, 0.0, r.width, h);
                    }
                    DrawerEdge::Bottom => {
                        let shown_h = r.height * shown;
                        let h = shown_h
                            + hover_ext
                            + if shown_h > 0.0 {
                                ctx.bottom_margin
                            } else {
                                0.0
                            };
                        push_rect(
                            &mut rects,
                            ctx.left_margin + r.x,
                            ctx.win_height - h,
                            r.width,
                            h,
                        );
                    }
                    DrawerEdge::Right => {
                        if r.is_open() || desc.show_on_hover {
                            let extra = if desc.show_on_hover { hover_ext } else { bt };
                            let w = r.width * shown + extra;
                            let x = if ctx.bar_position == "right" {
                                0.0
                            } else {
                                ctx.win_width - w
                            };
                            push_rect(&mut rects, x, ctx.top_margin + r.y, w, r.height);
                        }
                    }
                    DrawerEdge::Left => {
                        if r.is_open() || desc.show_on_hover {
                            let extra = if desc.show_on_hover { hover_ext } else { bt };
                            let w = r.width * shown + extra;
                            push_rect(&mut rects, 0.0, ctx.top_margin + r.y, w, r.height);
                        }
                    }
                    DrawerEdge::Floating => {
                        if r.visible && r.is_open() {
                            push_rect(
                                &mut rects,
                                ctx.left_margin + r.x,
                                ctx.top_margin + r.y,
                                r.width * shown,
                                r.height,
                            );
                        }
                    }
                }
            }
        }

        if ctx.overview_hover_top_left {
            push_rect(
                &mut rects,
                0.0,
                0.0,
                ctx.overview_hover_thickness,
                ctx.overview_hover_thickness,
            );
        }

        InputMaskMode::Regions(rects)
    }

    /// Collects `BlurRect`s for all visible, open, enabled drawers on `screen_name`.
    #[must_use]
    pub fn solve_blur_rects(
        &self,
        screen_name: &str,
        ctx: &RegistryScreenContext,
    ) -> Vec<BlurRect> {
        let mut out = Vec::with_capacity(self.descriptors.len());
        let Some(map) = self.screens.get(screen_name) else {
            return out;
        };
        for desc in &self.descriptors {
            if !desc.enabled {
                continue;
            }
            if let Some(st) = map.get(&desc.id) {
                let r = &st.region;
                if r.visible && r.is_open() && r.width > 0.0 && r.height > 0.0 {
                    out.push(BlurRect {
                        x: (ctx.left_margin + r.x).round() as i32,
                        y: (ctx.top_margin + r.y).round() as i32,
                        width: r.width.round() as i32,
                        height: r.height.round() as i32,
                    });
                }
            }
        }
        out
    }
}

fn push_rect(out: &mut Vec<InputRect>, x: f32, y: f32, w: f32, h: f32) {
    if !x.is_finite() || !y.is_finite() || !w.is_finite() || !h.is_finite() {
        return;
    }
    let wi = w.round() as i32;
    let hi = h.round() as i32;
    if wi > 0 && hi > 0 {
        out.push(InputRect {
            x: x.round() as i32,
            y: y.round() as i32,
            width: wi,
            height: hi,
        });
    }
}
