//! Per-screen exclusion zones and usable work area (`Exclusions.qml`).

use crate::drawers::visibilities::DrawerVisibilities;

/// Logical screen rectangle in output-local coordinates.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LogicalRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// Inputs required to compute `ExclusionsState`.
#[derive(Debug, Clone)]
pub struct ExclusionsInput<'a> {
    pub screen_width: i32,
    pub screen_height: i32,
    pub bar_position: &'a str,
    pub bar_exclusive_zone: i32,
    pub bar_is_island: bool,
    pub dock_enabled: bool,
    pub dock_position: &'a str,
    pub dock_exclusive_zone: i32,
    pub dock_content_thickness: i32,
    pub dock_island_margin: i32,
    pub dock_reserve_space: bool,
    pub dock_dodge_enabled: bool,
    pub dock_persistent: bool,
    pub border_thickness: i32,
    pub sidebar_enabled: bool,
    pub sidebar_pinned: bool,
    pub sidebar_width: i32,
    pub visibilities: &'a DrawerVisibilities,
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

impl ExclusionsState {
    /// Computes exclusion zones and usable area matching `Exclusions.qml`.
    #[must_use]
    pub fn compute(input: &ExclusionsInput<'_>) -> Self {
        let reserve_sidebar = input.sidebar_pinned
            && input.sidebar_enabled
            && (input.visibilities.sidebar || input.visibilities.sidebar_suspended);

        let default_border = if input.bar_is_island {
            0
        } else {
            input.border_thickness
        };

        let dock_additional = if input.dock_enabled
            && input.dock_reserve_space
            && !input.dock_dodge_enabled
            && (input.dock_persistent || input.visibilities.dock_panel)
        {
            input.dock_content_thickness + input.dock_island_margin
        } else {
            0
        };

        let edge_exclusion = |edge: &str| -> i32 {
            if input.bar_position == edge {
                input.bar_exclusive_zone
                    + if input.dock_position == edge {
                        dock_additional
                    } else {
                        0
                    }
            } else if input.dock_position == edge {
                if input.dock_enabled {
                    input.dock_exclusive_zone
                } else {
                    default_border
                }
            } else {
                default_border
            }
        };

        let left_exclusion = edge_exclusion("left")
            + if reserve_sidebar && input.bar_position == "right" {
                input.sidebar_width
            } else {
                0
            };
        let top_exclusion = edge_exclusion("top");
        let right_exclusion = edge_exclusion("right")
            + if reserve_sidebar && input.bar_position != "right" {
                input.sidebar_width
            } else {
                0
            };
        let bottom_exclusion = edge_exclusion("bottom");

        let usable_w = (input.screen_width - left_exclusion - right_exclusion).max(100);
        let usable_h = (input.screen_height - top_exclusion - bottom_exclusion).max(100);

        Self {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_usable_area_with_top_bar_and_pinned_sidebar() {
        let vis = DrawerVisibilities {
            bar: true,
            sidebar: true,
            ..Default::default()
        };
        let ex = ExclusionsState::compute(&ExclusionsInput {
            screen_width: 1920,
            screen_height: 1080,
            bar_position: "top",
            bar_exclusive_zone: 40,
            bar_is_island: false,
            dock_enabled: true,
            dock_position: "bottom",
            dock_exclusive_zone: 60,
            dock_content_thickness: 52,
            dock_island_margin: 8,
            dock_reserve_space: false,
            dock_dodge_enabled: true,
            dock_persistent: false,
            border_thickness: 8,
            sidebar_enabled: true,
            sidebar_pinned: true,
            sidebar_width: 360,
            visibilities: &vis,
        });
        assert_eq!(ex.top_exclusion, 40);
        assert_eq!(ex.left_exclusion, 8);
        assert_eq!(ex.right_exclusion, 8 + 360);
        assert_eq!(ex.usable_area.width, 1920 - 8 - 368);
        assert_eq!(ex.usable_area.height, 1080 - 40 - 60);
    }
}
