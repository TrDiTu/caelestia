//! Edge drag-to-open/close and hover-to-open hit-testing (`Interactions.qml`).

use super::{
    DrawerDescriptor, DrawerEdge, DrawerId, DrawerRegistry, PanelRegion, RegistryScreenContext,
};

/// Computes the centered `[min, max]` interval for a percentage `span` in `0.0..=100.0`.
#[must_use]
pub fn span_bounds(near: f32, far: f32, span: f32) -> (f32, f32) {
    if span >= 100.0 {
        return (near, far);
    }
    let half = (far - near) * span.clamp(0.0, 100.0) / 200.0;
    let centre = (near + far) * 0.5;
    (centre - half, centre + half)
}

fn non_anim_width(r: &PanelRegion) -> f32 {
    if r.non_anim_width > 0.0 {
        r.non_anim_width
    } else {
        r.width
    }
}

fn non_anim_height(r: &PanelRegion) -> f32 {
    if r.non_anim_height > 0.0 {
        r.non_anim_height
    } else {
        r.height
    }
}

fn within_panel_span(
    edge: DrawerEdge,
    r: &PanelRegion,
    ctx: &RegistryScreenContext,
    pos: (f32, f32),
    span: f32,
) -> bool {
    match edge {
        DrawerEdge::Top | DrawerEdge::Bottom => {
            let w = non_anim_width(r);
            if w <= 0.0 {
                return true;
            }
            let panel_x = ctx.left_margin + r.x;
            let near = panel_x - ctx.panel_rounding - ctx.left_margin;
            let far = panel_x + w + ctx.panel_rounding + ctx.right_margin;
            let (b0, b1) = span_bounds(near, far, span);
            pos.0 >= b0 && pos.0 <= b1
        }
        DrawerEdge::Left | DrawerEdge::Right => {
            let h = non_anim_height(r);
            if h <= 0.0 {
                return true;
            }
            let panel_y = ctx.top_margin + r.y;
            let near = panel_y - ctx.panel_rounding - ctx.top_margin;
            let far = panel_y + h + ctx.panel_rounding + ctx.bottom_margin;
            let (b0, b1) = span_bounds(near, far, span);
            pos.1 >= b0 && pos.1 <= b1
        }
        DrawerEdge::Floating => {
            let px = ctx.left_margin + r.x;
            let py = ctx.top_margin + r.y;
            pos.0 >= px && pos.0 <= px + r.width && pos.1 >= py && pos.1 <= py + r.height
        }
    }
}

fn in_drawer_area(
    desc: &DrawerDescriptor,
    r: &PanelRegion,
    ctx: &RegistryScreenContext,
    pos: (f32, f32),
    include_open_extent: bool,
) -> bool {
    let ext = DrawerRegistry::edge_extent(ctx, desc.hover_thickness);
    let shown = r.shown_fraction();
    let min_b = ctx.min_border_thickness.max(0.0);
    match desc.edge {
        DrawerEdge::Top => {
            let panel_h = if include_open_extent {
                r.height * shown
            } else {
                0.0
            };
            let span = if panel_h > 0.0 {
                100.0
            } else {
                desc.hover_width.clamp(0.0, 100.0)
            };
            pos.1 >= 0.0
                && pos.1 <= min_b.max(ext + panel_h)
                && within_panel_span(desc.edge, r, ctx, pos, span)
        }
        DrawerEdge::Bottom => {
            let panel_h = if include_open_extent {
                r.height * shown
            } else {
                0.0
            };
            let bottom_margin = if panel_h > 0.0 {
                ctx.bottom_margin
            } else {
                0.0
            };
            let span = if panel_h > 0.0 {
                100.0
            } else {
                desc.hover_width.clamp(0.0, 100.0)
            };
            pos.1 <= ctx.win_height
                && pos.1 >= ctx.win_height - min_b.max(ext + panel_h + bottom_margin)
                && within_panel_span(desc.edge, r, ctx, pos, span)
        }
        DrawerEdge::Left => {
            let panel_w = if include_open_extent {
                r.width * shown
            } else {
                0.0
            };
            let span = if panel_w > 0.0 {
                100.0
            } else {
                desc.hover_width.clamp(0.0, 100.0)
            };
            pos.0 >= 0.0
                && pos.0 <= min_b.max(ext + panel_w)
                && within_panel_span(desc.edge, r, ctx, pos, span)
        }
        DrawerEdge::Right => {
            let panel_w = if include_open_extent {
                r.width * shown
            } else {
                0.0
            };
            let span = if panel_w > 0.0 {
                100.0
            } else {
                desc.hover_width.clamp(0.0, 100.0)
            };
            pos.0 <= ctx.win_width
                && pos.0 >= ctx.win_width - min_b.max(ext + panel_w)
                && within_panel_span(desc.edge, r, ctx, pos, span)
        }
        DrawerEdge::Floating => {
            include_open_extent && r.is_open() && within_panel_span(desc.edge, r, ctx, pos, 100.0)
        }
    }
}

impl DrawerRegistry {
    /// Evaluates whether pointer `(x, y)` lies inside any enabled `show_on_hover` edge strip,
    /// using the exact same `edge_extent` as `solve_input_mask` and `hover_width` span.
    #[must_use]
    pub fn evaluate_hover(
        &self,
        screen_name: &str,
        ctx: &RegistryScreenContext,
        pos: (f32, f32),
    ) -> Option<DrawerId> {
        if ctx.has_fullscreen {
            return None;
        }
        let map = self.screens.get(screen_name)?;

        for desc in &self.descriptors {
            if !desc.enabled || !desc.show_on_hover {
                continue;
            }
            let Some(st) = map.get(&desc.id) else {
                continue;
            };
            if in_drawer_area(desc, &st.region, ctx, pos, true) {
                return Some(desc.id);
            }
        }
        None
    }

    /// Evaluates an edge drag `(start_x, start_y) -> (cur_x, cur_y)` for any enabled drawer.
    #[must_use]
    pub fn evaluate_drag(
        &self,
        screen_name: &str,
        ctx: &RegistryScreenContext,
        start: (f32, f32),
        current: (f32, f32),
    ) -> Option<(DrawerId, bool)> {
        if ctx.has_fullscreen {
            return None;
        }
        let dx = current.0 - start.0;
        let dy = current.1 - start.1;
        let map = self.screens.get(screen_name)?;

        for desc in &self.descriptors {
            if !desc.enabled || desc.drag_threshold <= 0.0 {
                continue;
            }
            let Some(st) = map.get(&desc.id) else {
                continue;
            };
            let is_open = st.open;
            if !in_drawer_area(desc, &st.region, ctx, start, true)
                || !within_panel_span(desc.edge, &st.region, ctx, current, 100.0)
            {
                continue;
            }
            match desc.edge {
                DrawerEdge::Top => {
                    if dy > desc.drag_threshold && !is_open {
                        return Some((desc.id, true));
                    }
                    if is_open && dy < -desc.drag_threshold {
                        return Some((desc.id, false));
                    }
                }
                DrawerEdge::Bottom => {
                    if dy < -desc.drag_threshold && !is_open {
                        return Some((desc.id, true));
                    }
                    if is_open && dy > desc.drag_threshold {
                        return Some((desc.id, false));
                    }
                }
                DrawerEdge::Right => {
                    if dx < -desc.drag_threshold && !is_open {
                        return Some((desc.id, true));
                    }
                    if is_open && dx > desc.drag_threshold {
                        return Some((desc.id, false));
                    }
                }
                DrawerEdge::Left => {
                    if dx > desc.drag_threshold && !is_open {
                        return Some((desc.id, true));
                    }
                    if is_open && dx < -desc.drag_threshold {
                        return Some((desc.id, false));
                    }
                }
                DrawerEdge::Floating => {}
            }
        }
        None
    }

    /// Records pointer press and returns `(id, false)` pairs for transient drawers
    /// dismissed by clicking outside all open panels (`Interactions.qml::onPressed`).
    pub fn on_pointer_press(
        &mut self,
        screen_name: &str,
        ctx: &RegistryScreenContext,
        pos: (f32, f32),
    ) -> Vec<(DrawerId, bool)> {
        self.ensure_screen(screen_name);
        let state = self
            .interactions
            .entry(screen_name.to_string())
            .or_default();
        state.pressed = true;
        state.drag_start = Some(pos);
        state.last_cursor = Some(pos);

        let has_open_overlay = ctx.focus_grab_active
            || self.transient_overlay_open(screen_name)
            || self.descriptors.iter().any(|d| {
                d.pinnable && d.enabled && self.state(screen_name, d.id).is_some_and(|s| s.open)
            });
        let captures = has_open_overlay || ctx.context_popout_open;
        let passthrough = self.sidebar_passthrough(screen_name, ctx.open_dialogs);
        if !captures || passthrough {
            return Vec::new();
        }

        let Some(map) = self.screens.get(screen_name) else {
            return Vec::new();
        };
        let inside_any = self.descriptors.iter().any(|desc| {
            desc.enabled
                && map
                    .get(&desc.id)
                    .is_some_and(|st| st.open && in_drawer_area(desc, &st.region, ctx, pos, true))
        });
        if inside_any {
            return Vec::new();
        }

        let mut changes = Vec::new();
        let interaction = self
            .interactions
            .entry(screen_name.to_string())
            .or_default();
        for desc in &self.descriptors {
            if desc.enabled
                && desc.is_transient_overlay
                && map.get(&desc.id).is_some_and(|st| st.open)
            {
                interaction.shortcut_active.insert(desc.id, false);
                changes.push((desc.id, false));
            }
        }
        changes
    }

    /// Processes pointer motion and returns `(id, open)` visibility transitions
    /// for hover-to-open, hover-leave-to-close, and drag-to-open/close.
    pub fn on_pointer_motion(
        &mut self,
        screen_name: &str,
        ctx: &RegistryScreenContext,
        pos: (f32, f32),
    ) -> Vec<(DrawerId, bool)> {
        self.ensure_screen(screen_name);
        {
            let interaction = self
                .interactions
                .entry(screen_name.to_string())
                .or_default();
            interaction.last_cursor = Some(pos);
        }
        if ctx.has_fullscreen {
            return Vec::new();
        }

        let mut changes: Vec<(DrawerId, bool)> = Vec::new();
        let Some(map) = self.screens.get(screen_name) else {
            return changes;
        };
        let interaction = self
            .interactions
            .entry(screen_name.to_string())
            .or_default();

        for desc in &self.descriptors {
            if !desc.enabled || !desc.show_on_hover {
                continue;
            }
            let Some(st) = map.get(&desc.id) else {
                continue;
            };
            let in_area = in_drawer_area(desc, &st.region, ctx, pos, true);
            let shortcut = interaction
                .shortcut_active
                .get(&desc.id)
                .copied()
                .unwrap_or(false);
            if !shortcut {
                if in_area != st.open {
                    changes.push((desc.id, in_area));
                }
            } else if in_area {
                interaction.shortcut_active.insert(desc.id, false);
            }
        }

        if interaction.pressed
            && let Some(start) = interaction.drag_start
            && let Some((id, target_open)) = self.evaluate_drag(screen_name, ctx, start, pos)
            && !changes.iter().any(|(existing, _)| *existing == id)
        {
            changes.push((id, target_open));
        }

        changes
    }

    /// Clears active pointer press/drag state on button release.
    pub fn on_pointer_release(&mut self, screen_name: &str) {
        if let Some(interaction) = self.interactions.get_mut(screen_name) {
            interaction.pressed = false;
            interaction.drag_start = None;
        }
    }

    /// Processes pointer leave and returns `(id, false)` for `show_on_hover` drawers
    /// that were not opened via shortcut/IPC (`!shortcut_active`).
    pub fn on_pointer_leave(&mut self, screen_name: &str) -> Vec<(DrawerId, bool)> {
        let mut changes = Vec::new();
        let interaction = self
            .interactions
            .entry(screen_name.to_string())
            .or_default();
        interaction.pressed = false;
        interaction.drag_start = None;
        interaction.last_cursor = None;

        let Some(map) = self.screens.get(screen_name) else {
            return changes;
        };
        for desc in &self.descriptors {
            if !desc.enabled || !desc.show_on_hover {
                continue;
            }
            let shortcut = interaction
                .shortcut_active
                .get(&desc.id)
                .copied()
                .unwrap_or(false);
            if !shortcut && map.get(&desc.id).is_some_and(|st| st.open) {
                changes.push((desc.id, false));
            }
        }
        changes
    }

    /// Updates `shortcut_active` when a drawer is opened/closed programmatically (IPC/shortcut).
    pub fn sync_shortcut_active(
        &mut self,
        screen_name: &str,
        id: DrawerId,
        ctx: &RegistryScreenContext,
        opened: bool,
    ) {
        self.ensure_screen(screen_name);
        if !opened {
            self.interactions
                .entry(screen_name.to_string())
                .or_default()
                .shortcut_active
                .insert(id, false);
            return;
        }
        let cursor = self
            .interactions
            .get(screen_name)
            .and_then(|s| s.last_cursor);
        let in_area = cursor.is_some_and(|pos| {
            self.descriptors
                .iter()
                .find(|d| d.id == id)
                .zip(self.screens.get(screen_name).and_then(|m| m.get(&id)))
                .is_some_and(|(desc, st)| in_drawer_area(desc, &st.region, ctx, pos, true))
        });
        self.interactions
            .entry(screen_name.to_string())
            .or_default()
            .shortcut_active
            .insert(id, !in_area);
    }

    /// Returns whether `id` is currently kept open by `shortcut_active` (`Interactions.qml`).
    #[must_use]
    pub fn is_shortcut_active(&self, screen_name: &str, id: DrawerId) -> bool {
        self.interactions
            .get(screen_name)
            .and_then(|s| s.shortcut_active.get(&id).copied())
            .unwrap_or(false)
    }
}
