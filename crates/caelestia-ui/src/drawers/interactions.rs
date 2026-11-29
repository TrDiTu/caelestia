//! Pure-geometry drawer hit-testing, edge hover triggers, and drag gestures (`Interactions.qml`).

use crate::drawers::panels::{PanelRegion, PanelsLayout};

/// Action emitted by `InteractionsState` on pointer hover, drag, or click-outside.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawerAction {
    None,
    OpenDashboard,
    CloseDashboard,
    OpenLauncher,
    CloseLauncher,
    OpenSidebar,
    CloseSidebar,
    OpenSession,
    CloseSession,
    OpenUtilities,
    CloseUtilities,
    OpenOsd,
    CloseOsd,
    DismissAllOverlays,
}

/// Configuration for edge hit-testing and drag thresholds (`Interactions.qml`).
#[derive(Debug, Clone)]
pub struct InteractionsConfig<'a> {
    pub screen_width: f32,
    pub screen_height: f32,
    pub bar_position: &'a str,
    pub bar_x: f32,
    pub bar_y: f32,
    pub bar_width: f32,
    pub bar_height: f32,
    pub bar_clamped_thickness: f32,
    pub panel_rounding: f32,
    pub drag_threshold: f32,
}

/// Tracks active pointer drag origin and shortcut-lock flags (`Interactions.qml`).
#[derive(Debug, Clone, Default)]
pub struct InteractionsState {
    pub drag_start: Option<(f32, f32)>,
    pub dashboard_shortcut_active: bool,
    pub osd_shortcut_active: bool,
    pub utilities_shortcut_active: bool,
}

impl InteractionsState {
    /// Checks whether `(x, y)` lies inside the bar strip (`Interactions.inBarArea`).
    #[must_use]
    pub fn in_bar_area(cfg: &InteractionsConfig<'_>, x: f32, y: f32) -> bool {
        match cfg.bar_position {
            "left" => {
                x < cfg.bar_x + cfg.bar_clamped_thickness
                    && y >= cfg.bar_y
                    && y <= cfg.bar_y + cfg.bar_height
            }
            "right" => {
                x > cfg.bar_x + cfg.bar_width - cfg.bar_clamped_thickness
                    && y >= cfg.bar_y
                    && y <= cfg.bar_y + cfg.bar_height
            }
            "top" => {
                y < cfg.bar_y + cfg.bar_clamped_thickness
                    && x >= cfg.bar_x
                    && x <= cfg.bar_x + cfg.bar_width
            }
            "bottom" => {
                y > cfg.bar_y + cfg.bar_height - cfg.bar_clamped_thickness
                    && x >= cfg.bar_x
                    && x <= cfg.bar_x + cfg.bar_width
            }
            _ => false,
        }
    }

    /// Checks whether `y` falls within `panel` vertical bounds (`Interactions.withinPanelHeight`).
    #[must_use]
    pub fn within_panel_height(
        panels: &PanelsLayout,
        panel: &PanelRegion,
        y: f32,
        panel_rounding: f32,
    ) -> bool {
        let py = panels.top_margin + panel.y;
        let ph = if panel.non_anim_height > 0.0 {
            panel.non_anim_height
        } else {
            panel.height
        };
        y >= (py - panel_rounding - panels.top_margin)
            && y <= (py + ph + panel_rounding + panels.bottom_margin)
    }

    /// Checks whether `x` falls within `panel` horizontal bounds (`Interactions.withinPanelWidth`).
    #[must_use]
    pub fn within_panel_width(
        panels: &PanelsLayout,
        panel: &PanelRegion,
        x: f32,
        panel_rounding: f32,
    ) -> bool {
        let px = panels.left_margin + panel.x;
        let pw = if panel.non_anim_width > 0.0 {
            panel.non_anim_width
        } else {
            panel.width
        };
        x >= (px - panel_rounding - panels.left_margin)
            && x <= (px + pw + panel_rounding + panels.right_margin)
    }

    /// Begins a pointer drag gesture at `(x, y)`.
    pub fn begin_drag(&mut self, x: f32, y: f32) {
        self.drag_start = Some((x, y));
    }

    /// Ends any active drag gesture.
    pub fn end_drag(&mut self) {
        self.drag_start = None;
    }

    /// Evaluates vertical edge-drag gestures for `dashboard` (top) and `launcher` (bottom).
    #[must_use]
    pub fn evaluate_vertical_drag(
        &self,
        cfg: &InteractionsConfig<'_>,
        y: f32,
        dashboard_open: bool,
        launcher_open: bool,
    ) -> DrawerAction {
        let Some((_, sy)) = self.drag_start else {
            return DrawerAction::None;
        };
        let dy = y - sy;
        if sy <= cfg.bar_clamped_thickness + 8.0 && dy >= cfg.drag_threshold && !dashboard_open {
            return DrawerAction::OpenDashboard;
        }
        if dashboard_open && dy <= -cfg.drag_threshold {
            return DrawerAction::CloseDashboard;
        }
        if sy >= cfg.screen_height - cfg.bar_clamped_thickness - 8.0
            && dy <= -cfg.drag_threshold
            && !launcher_open
        {
            return DrawerAction::OpenLauncher;
        }
        if launcher_open && dy >= cfg.drag_threshold {
            return DrawerAction::CloseLauncher;
        }
        DrawerAction::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bar_area_and_vertical_drag_triggers() {
        let cfg = InteractionsConfig {
            screen_width: 1920.0,
            screen_height: 1080.0,
            bar_position: "top",
            bar_x: 0.0,
            bar_y: 0.0,
            bar_width: 1920.0,
            bar_height: 40.0,
            bar_clamped_thickness: 40.0,
            panel_rounding: 16.0,
            drag_threshold: 24.0,
        };
        assert!(InteractionsState::in_bar_area(&cfg, 100.0, 20.0));
        assert!(!InteractionsState::in_bar_area(&cfg, 100.0, 80.0));

        let mut st = InteractionsState::default();
        st.begin_drag(500.0, 10.0);
        assert_eq!(
            st.evaluate_vertical_drag(&cfg, 50.0, false, false),
            DrawerAction::OpenDashboard
        );
    }
}
