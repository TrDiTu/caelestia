//! Compositor input-mask (`wl_surface.set_input_region`) and blur-region solver (`Regions.qml`).

use caelestia_wayland::{BlurRect, InputRect};

use crate::drawers::panels::{PanelRegion, PanelsLayout};

/// Input mask mode applied to the drawer `LayerSurface`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputMaskMode {
    /// Capture pointer input across the entire output (transient modal open).
    FullScreen,
    /// Pass all pointer input through (fullscreen window active).
    Empty,
    /// Capture only border strips, open panels, and edge hover triggers.
    Regions(Vec<InputRect>),
}

/// Inputs for solving `Regions.qml` input & blur masks.
#[derive(Debug, Clone)]
pub struct RegionsInput<'a> {
    pub win_width: f32,
    pub win_height: f32,
    pub border_thickness: f32,
    pub clamped_border_thickness: f32,
    pub bar_position: &'a str,
    pub bar_clamped_thickness: f32,
    pub bar_island_margin: f32,
    pub bar_is_island: bool,
    pub dock_enabled: bool,
    pub dock_visible: bool,
    pub dock_is_horizontal: bool,
    pub dock_position: &'a str,
    pub dock_x: f32,
    pub dock_y: f32,
    pub dock_width: f32,
    pub dock_height: f32,
    pub dock_clamped_length: f32,
    pub dock_show_on_hover: bool,
    pub dock_drag_threshold: f32,
    pub dashboard_enabled: bool,
    pub dashboard_hover_thickness: f32,
    pub launcher_enabled: bool,
    pub launcher_hover_thickness: f32,
    pub session_enabled: bool,
    pub sidebar_enabled: bool,
    pub osd_enabled: bool,
    pub osd_show_on_hover: bool,
    pub osd_hover_thickness: f32,
    pub utilities_enabled: bool,
    pub utilities_hover_thickness: f32,
    pub overview_enabled: bool,
    pub overview_hover_top_left: bool,
    pub overview_hover_thickness: f32,
    pub drag_mask_padding: f32,
    pub captures_overlay_input: bool,
    pub sidebar_passthrough: bool,
    pub has_fullscreen: bool,
    pub panels: &'a PanelsLayout,
}

/// Solves Wayland `InputRect`s and `BlurRect`s for a drawer window (`Regions.qml`).
pub struct RegionsSolver;

impl RegionsSolver {
    /// Computes `edgeExtent(hoverThickness)` (`Math.max(borderThickness, hoverThickness)`).
    #[must_use]
    pub fn edge_extent(border_thickness: f32, hover_thickness: f32) -> f32 {
        border_thickness.max(hover_thickness)
    }

    /// Computes `InputMaskMode` matching `ContentWindow.mask` + `Regions.qml`.
    #[must_use]
    pub fn solve_input_mask(input: &RegionsInput<'_>) -> InputMaskMode {
        if input.captures_overlay_input && !input.sidebar_passthrough {
            return InputMaskMode::FullScreen;
        }
        if input.has_fullscreen {
            return InputMaskMode::Empty;
        }

        let bt = if input.bar_is_island {
            0.0
        } else {
            input.border_thickness
        };
        let ct = if input.bar_is_island {
            0.0
        } else {
            input.clamped_border_thickness
        };

        let bar_l = if input.bar_position == "left" {
            input.bar_clamped_thickness + input.bar_island_margin
        } else {
            ct
        };
        let bar_r = if input.bar_position == "right" {
            input.bar_clamped_thickness + input.bar_island_margin
        } else {
            ct
        };
        let bar_t = if input.bar_position == "top" {
            input.bar_clamped_thickness + input.bar_island_margin
        } else {
            ct
        };
        let bar_b = if input.bar_position == "bottom" {
            input.bar_clamped_thickness + input.bar_island_margin
        } else {
            ct
        };

        let mut rects = Vec::with_capacity(14);
        // 4 outer border / bar strips around the passthrough center.
        push_if_nonempty(
            &mut rects,
            0.0,
            0.0,
            bar_l + input.drag_mask_padding,
            input.win_height,
        );
        push_if_nonempty(
            &mut rects,
            input.win_width - bar_r - input.drag_mask_padding,
            0.0,
            bar_r + input.drag_mask_padding,
            input.win_height,
        );
        push_if_nonempty(
            &mut rects,
            0.0,
            0.0,
            input.win_width,
            bar_t + input.drag_mask_padding,
        );
        push_if_nonempty(
            &mut rects,
            0.0,
            input.win_height - bar_b - input.drag_mask_padding,
            input.win_width,
            bar_b + input.drag_mask_padding,
        );

        let p = input.panels;
        if input.dashboard_enabled {
            let h = p.dashboard.height * p.dashboard.shown_fraction()
                + Self::edge_extent(bt, input.dashboard_hover_thickness);
            push_if_nonempty(
                &mut rects,
                p.left_margin + p.dashboard.x,
                0.0,
                p.dashboard.width,
                h,
            );
        }
        if input.launcher_enabled {
            let shown = p.launcher.height * p.launcher.shown_fraction();
            let h = shown
                + Self::edge_extent(bt, input.launcher_hover_thickness)
                + if shown > 0.0 { p.bottom_margin } else { 0.0 };
            push_if_nonempty(
                &mut rects,
                p.left_margin + p.launcher.x,
                input.win_height - h,
                p.launcher.width,
                h,
            );
        }
        if input.sidebar_enabled && p.sidebar.is_open() {
            let w = p.sidebar.width * p.sidebar.shown_fraction() + bt;
            let x = if input.bar_position == "right" {
                0.0
            } else {
                input.win_width - w
            };
            push_panel(
                &mut rects,
                x,
                p.top_margin + p.sidebar.y,
                w,
                p.sidebar.height,
            );
        }
        if input.session_enabled && p.session.is_open() {
            let w = p.session.width * p.session.shown_fraction() + bt;
            let x = if input.bar_position == "right" {
                0.0
            } else {
                input.win_width - w
            };
            push_panel(
                &mut rects,
                x,
                p.top_margin + p.session.y,
                w,
                p.session.height,
            );
        }
        if input.osd_enabled && (p.osd.is_open() || input.osd_show_on_hover) {
            let w = p.osd.width * p.osd.shown_fraction()
                + if input.osd_show_on_hover {
                    Self::edge_extent(bt, input.osd_hover_thickness)
                } else {
                    0.0
                };
            let x = if input.bar_position == "right" {
                0.0
            } else {
                input.win_width - w
            };
            push_panel(&mut rects, x, p.top_margin + p.osd.y, w, p.osd.height);
        }
        if input.utilities_enabled {
            let h = p.utilities.height * p.utilities.shown_fraction()
                + Self::edge_extent(bt, input.utilities_hover_thickness);
            let y = if input.bar_position == "bottom" {
                0.0
            } else {
                input.win_height - h
            };
            push_panel(
                &mut rects,
                p.left_margin + p.utilities.x,
                y,
                p.utilities.width,
                h,
            );
        }
        if p.notifications.visible && p.notifications.height > 0.0 {
            push_panel(
                &mut rects,
                p.left_margin + p.notifications.x,
                p.top_margin + p.notifications.y,
                p.notifications.width,
                p.notifications.height,
            );
        }
        if p.popouts.visible && p.popouts.is_open() {
            let w = p.popouts.width * p.popouts.shown_fraction();
            push_panel(
                &mut rects,
                p.left_margin + p.popouts.x,
                p.top_margin + p.popouts.y,
                w,
                p.popouts.height,
            );
        }
        if input.dock_enabled {
            let (dw, dh) = if input.dock_visible {
                (input.dock_width, input.dock_height)
            } else if input.dock_is_horizontal {
                (
                    input.dock_clamped_length,
                    if input.dock_show_on_hover {
                        Self::edge_extent(bt, input.dock_drag_threshold)
                    } else {
                        0.0
                    },
                )
            } else {
                (
                    if input.dock_show_on_hover {
                        Self::edge_extent(bt, input.dock_drag_threshold)
                    } else {
                        0.0
                    },
                    input.dock_clamped_length,
                )
            };
            push_if_nonempty(&mut rects, input.dock_x, input.dock_y, dw, dh);
        }
        if input.overview_enabled && input.overview_hover_top_left {
            push_if_nonempty(
                &mut rects,
                0.0,
                0.0,
                input.overview_hover_thickness,
                input.overview_hover_thickness,
            );
        }

        InputMaskMode::Regions(rects)
    }

    /// Collects compositor blur rectangles for all currently visible open panels.
    #[must_use]
    pub fn solve_blur_rects(panels: &PanelsLayout) -> Vec<BlurRect> {
        let mut out = Vec::with_capacity(8);
        let add_panel = |out: &mut Vec<BlurRect>, p: &PanelRegion| {
            if p.visible && p.is_open() && p.width > 0.0 && p.height > 0.0 {
                out.push(BlurRect {
                    x: (panels.left_margin + p.x).round() as i32,
                    y: (panels.top_margin + p.y).round() as i32,
                    width: p.width.round() as i32,
                    height: p.height.round() as i32,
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
            add_panel(&mut out, p);
        }
        out
    }
}

fn push_panel(out: &mut Vec<InputRect>, x: f32, y: f32, w: f32, h: f32) {
    push_if_nonempty(out, x, y, w, h);
}

fn push_if_nonempty(out: &mut Vec<InputRect>, x: f32, y: f32, w: f32, h: f32) {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn base_input<'a>(panels: &'a PanelsLayout) -> RegionsInput<'a> {
        RegionsInput {
            win_width: 1920.0,
            win_height: 1080.0,
            border_thickness: 8.0,
            clamped_border_thickness: 8.0,
            bar_position: "top",
            bar_clamped_thickness: 40.0,
            bar_island_margin: 0.0,
            bar_is_island: false,
            dock_enabled: false,
            dock_visible: false,
            dock_is_horizontal: true,
            dock_position: "bottom",
            dock_x: 0.0,
            dock_y: 0.0,
            dock_width: 0.0,
            dock_height: 0.0,
            dock_clamped_length: 0.0,
            dock_show_on_hover: false,
            dock_drag_threshold: 20.0,
            dashboard_enabled: true,
            dashboard_hover_thickness: 4.0,
            launcher_enabled: true,
            launcher_hover_thickness: 4.0,
            session_enabled: true,
            sidebar_enabled: true,
            osd_enabled: true,
            osd_show_on_hover: false,
            osd_hover_thickness: 4.0,
            utilities_enabled: true,
            utilities_hover_thickness: 4.0,
            overview_enabled: true,
            overview_hover_top_left: true,
            overview_hover_thickness: 8.0,
            drag_mask_padding: 0.0,
            captures_overlay_input: false,
            sidebar_passthrough: false,
            has_fullscreen: false,
            panels,
        }
    }

    #[test]
    fn fullscreen_empty_and_overlay_fullscreen_mask() {
        let panels = PanelsLayout::default();
        let mut inp = base_input(&panels);
        inp.has_fullscreen = true;
        assert_eq!(RegionsSolver::solve_input_mask(&inp), InputMaskMode::Empty);

        inp.has_fullscreen = false;
        inp.captures_overlay_input = true;
        assert_eq!(
            RegionsSolver::solve_input_mask(&inp),
            InputMaskMode::FullScreen
        );

        inp.sidebar_passthrough = true;
        assert!(matches!(
            RegionsSolver::solve_input_mask(&inp),
            InputMaskMode::Regions(_)
        ));
    }
}
