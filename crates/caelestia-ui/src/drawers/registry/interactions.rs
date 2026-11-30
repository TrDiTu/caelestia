//! Edge drag-to-open/close and hover-to-open hit-testing (`Interactions.qml`).

use super::{DrawerEdge, DrawerId, DrawerRegistry, RegistryScreenContext};

impl DrawerRegistry {
    /// Evaluates whether pointer `(x, y)` lies inside any enabled `show_on_hover` edge strip,
    /// using the exact same `edge_extent` as `solve_input_mask` (`5f86c3e3`).
    #[must_use]
    pub fn evaluate_hover(
        &self,
        screen_name: &str,
        ctx: &RegistryScreenContext,
        pos: (f32, f32),
    ) -> Option<DrawerId> {
        let (x, y) = pos;
        let map = self.screens.get(screen_name)?;

        for desc in &self.descriptors {
            if !desc.enabled || !desc.show_on_hover {
                continue;
            }
            let Some(st) = map.get(&desc.id) else {
                continue;
            };
            let ext = Self::edge_extent(ctx, desc.hover_thickness);
            let r = &st.region;
            let hit = match desc.edge {
                DrawerEdge::Top => {
                    let rx0 = ctx.left_margin + r.x;
                    y >= 0.0 && y <= ext && x >= rx0 && x <= rx0 + r.width
                }
                DrawerEdge::Bottom => {
                    let rx0 = ctx.left_margin + r.x;
                    y >= ctx.win_height - ext
                        && y <= ctx.win_height
                        && x >= rx0
                        && x <= rx0 + r.width
                }
                DrawerEdge::Left => {
                    let ry0 = ctx.top_margin + r.y;
                    x >= 0.0 && x <= ext && y >= ry0 && y <= ry0 + r.height
                }
                DrawerEdge::Right => {
                    let ry0 = ctx.top_margin + r.y;
                    x >= ctx.win_width - ext
                        && x <= ctx.win_width
                        && y >= ry0
                        && y <= ry0 + r.height
                }
                DrawerEdge::Floating => false,
            };
            if hit {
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
        let (sx, sy) = start;
        let (cx, cy) = current;
        let dx = cx - sx;
        let dy = cy - sy;
        let map = self.screens.get(screen_name)?;

        for desc in &self.descriptors {
            if !desc.enabled || desc.drag_threshold <= 0.0 {
                continue;
            }
            let is_open = map.get(&desc.id).is_some_and(|s| s.open);
            let edge_depth = ctx.bar_clamped_thickness + ctx.bar_island_margin + 8.0;
            match desc.edge {
                DrawerEdge::Top => {
                    if sy <= edge_depth && dy >= desc.drag_threshold && !is_open {
                        return Some((desc.id, true));
                    }
                    if is_open && dy <= -desc.drag_threshold {
                        return Some((desc.id, false));
                    }
                }
                DrawerEdge::Bottom => {
                    if sy >= ctx.win_height - edge_depth && dy <= -desc.drag_threshold && !is_open {
                        return Some((desc.id, true));
                    }
                    if is_open && dy >= desc.drag_threshold {
                        return Some((desc.id, false));
                    }
                }
                DrawerEdge::Right => {
                    if sx >= ctx.win_width - edge_depth && dx <= -desc.drag_threshold && !is_open {
                        return Some((desc.id, true));
                    }
                    if is_open && dx >= desc.drag_threshold {
                        return Some((desc.id, false));
                    }
                }
                DrawerEdge::Left => {
                    if sx <= edge_depth && dx >= desc.drag_threshold && !is_open {
                        return Some((desc.id, true));
                    }
                    if is_open && dx <= -desc.drag_threshold {
                        return Some((desc.id, false));
                    }
                }
                DrawerEdge::Floating => {}
            }
        }
        None
    }
}
