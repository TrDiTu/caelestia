//! Cross-panel layout invariants (`notif_room`, `side_column_width`, `wants_keyboard`, `layer`).

use caelestia_wayland::{KeyboardInteractivity, Layer};

use super::{DrawerEdge, DrawerId, DrawerRegistry, PanelRegion, RegistryScreenContext};

impl DrawerRegistry {
    /// Computes remaining vertical space below open `counts_for_notif_room` drawers.
    #[must_use]
    pub fn notif_room(&self, screen_name: &str, ctx: &RegistryScreenContext) -> f32 {
        let mut lowest = 0.0_f32;
        if let Some(map) = self.screens.get(screen_name) {
            for desc in &self.descriptors {
                if desc.enabled
                    && desc.counts_for_notif_room
                    && let Some(st) = map.get(&desc.id)
                    && st.region.is_open()
                {
                    lowest = lowest.max(st.region.y + st.region.height);
                }
            }
        }
        (ctx.win_height - ctx.top_margin - ctx.bottom_margin - lowest).max(0.0)
    }

    /// Computes shared `side_column_width` across `in_side_column` drawers (`f7cc66f1`).
    #[must_use]
    pub fn side_column_width(&self, screen_name: &str) -> f32 {
        let mut max_w = 0.0_f32;
        if let Some(map) = self.screens.get(screen_name) {
            for desc in &self.descriptors {
                if desc.enabled
                    && desc.in_side_column
                    && let Some(st) = map.get(&desc.id)
                    && st.region.visible
                {
                    max_w = max_w.max(st.region.width * st.region.shown_fraction());
                }
            }
        }
        max_w
    }

    /// Returns `true` when any enabled open drawer requests keyboard focus (`c13fd151`).
    #[must_use]
    pub fn wants_keyboard(&self, screen_name: &str) -> bool {
        let Some(map) = self.screens.get(screen_name) else {
            return false;
        };
        self.descriptors.iter().any(|desc| {
            desc.enabled
                && desc.wants_keyboard
                && map
                    .get(&desc.id)
                    .is_some_and(|st| st.open || st.region.is_open())
        })
    }

    /// Returns `KeyboardInteractivity` derived from `wants_keyboard`.
    #[must_use]
    pub fn keyboard_interactivity(&self, screen_name: &str) -> KeyboardInteractivity {
        if self.wants_keyboard(screen_name) {
            KeyboardInteractivity::OnDemand
        } else {
            KeyboardInteractivity::None
        }
    }

    /// Returns `true` when an open `Popouts` drawer overlaps `Notifications` (`b73ca090`).
    #[must_use]
    pub fn popout_covers_notifications(&self, screen_name: &str) -> bool {
        let Some(pop) = self.state(screen_name, DrawerId::Popouts) else {
            return false;
        };
        let Some(notif) = self.state(screen_name, DrawerId::Notifications) else {
            return false;
        };
        if !pop.region.visible || !pop.region.is_open() || notif.region.height <= 0.0 {
            return false;
        }
        pop.region.x < notif.region.x + notif.region.width
            && pop.region.x + pop.region.non_anim_width > notif.region.x
            && pop.region.y < notif.region.y + notif.region.height
            && pop.region.y + pop.region.non_anim_height > notif.region.y
    }

    /// Selects `Layer::Overlay` vs `Layer::Top`.
    #[must_use]
    pub fn target_layer(&self, screen_name: &str, ctx: &RegistryScreenContext) -> Layer {
        let has_open_overlay = ctx.focus_grab_active
            || self.transient_overlay_open(screen_name)
            || self.descriptors.iter().any(|d| {
                d.pinnable && d.enabled && self.state(screen_name, d.id).is_some_and(|s| s.open)
            });
        let captures = has_open_overlay || ctx.context_popout_open;
        if !self.wants_keyboard(screen_name)
            && (captures || ctx.osd_active || (ctx.actual_fullscreen && ctx.show_over_fullscreen))
        {
            Layer::Overlay
        } else {
            Layer::Top
        }
    }

    /// Computes a drawer's [`PanelRegion`] at an explicit `offset_scale` (`0.0` = open, `1.0` = closed).
    #[must_use]
    pub fn solve_panel_region_at_offset(
        &self,
        screen_name: &str,
        id: DrawerId,
        ctx: &RegistryScreenContext,
        offset_scale: f32,
        panel_size: (f32, f32),
    ) -> PanelRegion {
        let desc = self.descriptors.iter().find(|d| d.id == id);
        let edge = desc.map_or(DrawerEdge::Top, |d| d.edge);
        let radius = desc.map_or(ctx.panel_rounding, |d| d.radius);
        let deform_scale = desc.map_or(0.0, |d| d.deform_scale);

        let usable_w = (ctx.win_width - ctx.left_margin - ctx.right_margin).max(1.0);
        let usable_h = (ctx.win_height - ctx.top_margin - ctx.bottom_margin).max(1.0);
        let w = panel_size.0.max(0.0);
        let h = panel_size.1.max(0.0);
        let column = self.side_column_width(screen_name);

        let centered_x = || -> f32 {
            let c = ((usable_w - w) * 0.5).max(0.0);
            if column <= 0.0 {
                c
            } else if ctx.bar_position == "right" {
                c.max(column + ctx.side_column_gap)
            } else {
                c.min((usable_w - column - w - ctx.side_column_gap).max(0.0))
            }
        };

        let (base_x, base_y) = match edge {
            DrawerEdge::Top => (centered_x(), 0.0),
            DrawerEdge::Bottom => (centered_x(), (usable_h - h).max(0.0)),
            DrawerEdge::Right => ((usable_w - w).max(0.0), ((usable_h - h) * 0.5).max(0.0)),
            DrawerEdge::Left => (0.0, ((usable_h - h) * 0.5).max(0.0)),
            DrawerEdge::Floating => (centered_x(), ((usable_h - h) * 0.5).max(0.0)),
        };

        let (x, y) = match edge {
            DrawerEdge::Top => (base_x, base_y - h * offset_scale),
            DrawerEdge::Bottom => (base_x, base_y + h * offset_scale),
            DrawerEdge::Left => (base_x - w * offset_scale, base_y),
            DrawerEdge::Right => (base_x + w * offset_scale, base_y),
            DrawerEdge::Floating => (base_x, base_y),
        };

        PanelRegion {
            x,
            y,
            width: w,
            height: h,
            non_anim_width: w,
            non_anim_height: h,
            offset_scale,
            visible: offset_scale < 1.0,
            radius,
            deform_scale,
        }
    }

    /// Computes a drawer's [`PanelRegion`] using global screen bounds, `side_column_width`,
    /// and descriptor `radius`/`deform_scale` (`Panels.qml` lines 327-335).
    #[must_use]
    pub fn solve_panel_region(
        &self,
        screen_name: &str,
        id: DrawerId,
        ctx: &RegistryScreenContext,
        open: bool,
        panel_size: (f32, f32),
    ) -> PanelRegion {
        self.solve_panel_region_at_offset(
            screen_name,
            id,
            ctx,
            if open { 0.0 } else { 1.0 },
            panel_size,
        )
    }
}
