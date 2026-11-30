//! Descriptor-driven exclusion zones and usable work area (`Exclusions.qml`).

use super::{DrawerEdge, DrawerRegistry, RegistryScreenContext};

/// Logical screen rectangle in output-local coordinates.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LogicalRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// Computed 4-edge layer-shell exclusion zones and usable area (`Exclusions.qml`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ExclusionsState {
    pub left_exclusion: i32,
    pub top_exclusion: i32,
    pub right_exclusion: i32,
    pub bottom_exclusion: i32,
    pub usable_area: LogicalRect,
}

impl DrawerRegistry {
    /// Computes 4-edge Wayland exclusion zones and `usable_area` from registered descriptors
    /// (`exclusive_zone` + `reserve_when_open` + `pinnable` suspended invariants).
    #[must_use]
    pub fn solve_exclusions(
        &self,
        screen_name: &str,
        ctx: &RegistryScreenContext,
    ) -> ExclusionsState {
        let default_border = if ctx.bar_is_island {
            0
        } else {
            ctx.border_thickness.round() as i32
        };
        let screen_w = ctx.win_width.round() as i32;
        let screen_h = ctx.win_height.round() as i32;

        let mut left_sum = 0_i32;
        let mut top_sum = 0_i32;
        let mut right_sum = 0_i32;
        let mut bottom_sum = 0_i32;
        let mut left_has = false;
        let mut top_has = false;
        let mut right_has = false;
        let mut bottom_has = false;

        let map = self.screens.get(screen_name);
        for desc in &self.descriptors {
            if !desc.enabled || !desc.reserve_when_open || desc.exclusive_zone <= 0 {
                continue;
            }
            let st = map.and_then(|m| m.get(&desc.id));
            let active = st.is_some_and(|s| s.open || (desc.pinnable && s.pinned && s.suspended));
            if !active {
                continue;
            }
            match desc.edge {
                DrawerEdge::Left => {
                    left_sum += desc.exclusive_zone;
                    left_has = true;
                }
                DrawerEdge::Top => {
                    top_sum += desc.exclusive_zone;
                    top_has = true;
                }
                DrawerEdge::Right => {
                    right_sum += desc.exclusive_zone;
                    right_has = true;
                }
                DrawerEdge::Bottom => {
                    bottom_sum += desc.exclusive_zone;
                    bottom_has = true;
                }
                DrawerEdge::Floating => {}
            }
        }

        let left_exclusion = if left_has { left_sum } else { default_border };
        let top_exclusion = if top_has { top_sum } else { default_border };
        let right_exclusion = if right_has { right_sum } else { default_border };
        let bottom_exclusion = if bottom_has {
            bottom_sum
        } else {
            default_border
        };

        let usable_w = (screen_w - left_exclusion - right_exclusion).max(100);
        let usable_h = (screen_h - top_exclusion - bottom_exclusion).max(100);

        ExclusionsState {
            left_exclusion,
            top_exclusion,
            right_exclusion,
            bottom_exclusion,
            usable_area: LogicalRect {
                x: left_exclusion,
                y: top_exclusion,
                width: usable_w,
                height: usable_h,
            },
        }
    }
}
