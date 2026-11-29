//! Shared panel coordinate space, notification room, keyboard focus, and layer selection (`Panels.qml`).

use caelestia_wayland::{KeyboardInteractivity, Layer};

use crate::drawers::visibilities::DrawerVisibilities;

/// Geometry and animation progress of a single drawer panel (`Panels.qml`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PanelRegion {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub non_anim_width: f32,
    pub non_anim_height: f32,
    /// `0.0` = fully open, `1.0` = fully closed/offscreen.
    pub offset_scale: f32,
    pub visible: bool,
    pub radius: f32,
    pub deform_scale: f32,
}

impl PanelRegion {
    /// Returns the visible fraction (`1.0 - offset_scale`) clamped to `[0.0, 1.0]`.
    #[must_use]
    pub fn shown_fraction(&self) -> f32 {
        (1.0 - self.offset_scale).clamp(0.0, 1.0)
    }

    /// Returns `true` when the panel is at least partially visible (`offset_scale < 1.0`).
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.offset_scale < 1.0
    }
}

/// All drawer panel regions and derived layout invariants for one screen (`Panels.qml`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PanelsLayout {
    pub screen_width: f32,
    pub screen_height: f32,
    pub left_margin: f32,
    pub right_margin: f32,
    pub top_margin: f32,
    pub bottom_margin: f32,
    pub bar_is_horizontal: bool,
    pub bar_position: String,
    pub sidebar_on_left: bool,
    pub dashboard: PanelRegion,
    pub launcher: PanelRegion,
    pub launcher_avatar: PanelRegion,
    pub session: PanelRegion,
    pub sidebar: PanelRegion,
    pub osd: PanelRegion,
    pub notifications: PanelRegion,
    pub utilities: PanelRegion,
    pub popouts: PanelRegion,
    pub overview_visible: bool,
    pub widget_settings_open: bool,
}

impl PanelsLayout {
    /// Remaining vertical space below open `osd`, `session`, and `utilities` (`Panels.notifRoom`).
    #[must_use]
    pub fn notif_room(&self) -> f32 {
        let mut lowest = 0.0_f32;
        for p in [&self.osd, &self.session, &self.utilities] {
            if p.is_open() {
                lowest = lowest.max(p.y + p.height);
            }
        }
        (self.screen_height - self.top_margin - self.bottom_margin - lowest).max(0.0)
    }

    /// Width of the shared `sidebar` / `utilities` column (`Panels.sideColumnWidth`).
    #[must_use]
    pub fn side_column_width(&self) -> f32 {
        let s = if self.sidebar.visible {
            self.sidebar.width * self.sidebar.shown_fraction()
        } else {
            0.0
        };
        let u = if self.utilities.visible {
            self.utilities.width * self.utilities.shown_fraction()
        } else {
            0.0
        };
        s.max(u)
    }

    /// Whether the drawer window must request keyboard focus (`Panels.wantsKeyboard`).
    #[must_use]
    pub fn wants_keyboard(&self, vis: &DrawerVisibilities) -> bool {
        self.launcher.is_open()
            || self.session.is_open()
            || self.dashboard.is_open()
            || self.sidebar.is_open()
            || self.overview_visible
            || self.utilities.is_open()
            || (self.popouts.visible && vis.popouts && !vis.popout_is_dock)
            || self.widget_settings_open
    }

    /// Returns `KeyboardInteractivity::OnDemand` when `wants_keyboard` is true, else `None`.
    #[must_use]
    pub fn keyboard_interactivity(&self, vis: &DrawerVisibilities) -> KeyboardInteractivity {
        if self.wants_keyboard(vis) {
            KeyboardInteractivity::OnDemand
        } else {
            KeyboardInteractivity::None
        }
    }

    /// Whether an open bar popout overlaps the notification stack (`Panels.popoutCoversNotifications`).
    #[must_use]
    pub fn popout_covers_notifications(&self, vis: &DrawerVisibilities) -> bool {
        if !self.popouts.visible || !self.popouts.is_open() || vis.popout_is_dock {
            return false;
        }
        if self.notifications.height <= 0.0 {
            return false;
        }
        let pop_w = self.popouts.non_anim_width;
        let pop_h = self.popouts.non_anim_height;
        let pop_x = self.popouts.x;
        let pop_y = if self.bar_is_horizontal && !vis.popout_is_detached {
            if self.bar_position == "bottom" {
                (self.screen_height - self.top_margin - self.bottom_margin) - pop_h
            } else {
                0.0
            }
        } else {
            self.popouts.y
        };
        pop_x < self.notifications.x + self.notifications.width
            && pop_x + pop_w > self.notifications.x
            && pop_y < self.notifications.y + self.notifications.height
            && pop_y + pop_h > self.notifications.y
    }

    /// Selects `Layer::Overlay` vs `Layer::Top` (`ContentWindow.WlrLayershell.layer`).
    #[must_use]
    pub fn target_layer(
        &self,
        vis: &DrawerVisibilities,
        captures_overlay_input: bool,
        osd_active: bool,
        show_over_fullscreen: bool,
        actual_fullscreen: bool,
    ) -> Layer {
        if !self.wants_keyboard(vis)
            && (captures_overlay_input || osd_active || (actual_fullscreen && show_over_fullscreen))
        {
            Layer::Overlay
        } else {
            Layer::Top
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_notif_room_and_keyboard_focus() {
        let vis = DrawerVisibilities::default();
        let mut layout = PanelsLayout {
            screen_width: 1920.0,
            screen_height: 1080.0,
            osd: PanelRegion {
                y: 20.0,
                height: 200.0,
                offset_scale: 0.0,
                ..Default::default()
            },
            launcher: PanelRegion {
                offset_scale: 1.0,
                ..Default::default()
            },
            dashboard: PanelRegion {
                offset_scale: 1.0,
                ..Default::default()
            },
            session: PanelRegion {
                offset_scale: 1.0,
                ..Default::default()
            },
            sidebar: PanelRegion {
                offset_scale: 1.0,
                ..Default::default()
            },
            utilities: PanelRegion {
                offset_scale: 1.0,
                ..Default::default()
            },
            ..Default::default()
        };
        assert!((layout.notif_room() - 860.0).abs() < 0.01);
        assert_eq!(
            layout.keyboard_interactivity(&vis),
            KeyboardInteractivity::None
        );

        layout.launcher.offset_scale = 0.0;
        assert_eq!(
            layout.keyboard_interactivity(&vis),
            KeyboardInteractivity::OnDemand
        );
    }
}
