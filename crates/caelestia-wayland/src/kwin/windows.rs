//! KWin `org_kde_plasma_window_management` (capped @ v16) and logical-space overlap detection.

#![forbid(unsafe_code)]

use std::collections::HashMap;

use wayland_protocols_plasma::plasma_window_management::client::org_kde_plasma_window::OrgKdePlasmaWindow;

const STATE_ACTIVE: u32 = 1 << 0;
const STATE_MINIMIZED: u32 = 1 << 1;
const STATE_MAXIMIZED: u32 = 1 << 2;
const STATE_FULLSCREEN: u32 = 1 << 3;
const STATE_SKIP_TASKBAR: u32 = 1 << 6;
const STATE_ON_ALL_DESKTOPS: u32 = 1 << 10;

/// Logical-space rectangle (`wl_output` scale-aware coordinates).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LogicalRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl LogicalRect {
    #[must_use]
    pub const fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    #[must_use]
    pub const fn overlaps(self, other: Self) -> bool {
        if self.width <= 0 || self.height <= 0 || other.width <= 0 || other.height <= 0 {
            return false;
        }
        let ax2 = self.x.saturating_add(self.width);
        let ay2 = self.y.saturating_add(self.height);
        let bx2 = other.x.saturating_add(other.width);
        let by2 = other.y.saturating_add(other.height);
        self.x < bx2 && ax2 > other.x && self.y < by2 && ay2 > other.y
    }
}

#[derive(Debug, Clone)]
pub struct PlasmaWindowInfo {
    pub internal_id: u32,
    pub uuid: String,
    pub title: String,
    pub app_id: String,
    pub geometry: LogicalRect,
    pub active: bool,
    pub minimized: bool,
    pub maximized: bool,
    pub fullscreen: bool,
    pub skip_taskbar: bool,
    pub on_all_desktops: bool,
    pub virtual_desktops: Vec<String>,
    pub handle: Option<OrgKdePlasmaWindow>,
}

impl PlasmaWindowInfo {
    #[must_use]
    pub fn from_uuid(internal_id: u32, uuid: String, handle: OrgKdePlasmaWindow) -> Self {
        Self {
            internal_id,
            uuid,
            title: String::new(),
            app_id: String::new(),
            geometry: LogicalRect::default(),
            active: false,
            minimized: false,
            maximized: false,
            fullscreen: false,
            skip_taskbar: false,
            on_all_desktops: false,
            virtual_desktops: Vec::new(),
            handle: Some(handle),
        }
    }

    pub fn apply_state_flags(&mut self, flags: u32) {
        self.active = (flags & STATE_ACTIVE) != 0;
        self.minimized = (flags & STATE_MINIMIZED) != 0;
        self.maximized = (flags & STATE_MAXIMIZED) != 0;
        self.fullscreen = (flags & STATE_FULLSCREEN) != 0;
        self.skip_taskbar = (flags & STATE_SKIP_TASKBAR) != 0;
        self.on_all_desktops = (flags & STATE_ON_ALL_DESKTOPS) != 0;
    }
}

#[derive(Debug, Default)]
pub struct PlasmaWindowStore {
    windows: HashMap<String, PlasmaWindowInfo>,
}

impl PlasmaWindowStore {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, info: PlasmaWindowInfo) {
        self.windows.insert(info.uuid.clone(), info);
    }

    pub fn get_mut(&mut self, uuid: &str) -> Option<&mut PlasmaWindowInfo> {
        self.windows.get_mut(uuid)
    }

    pub fn remove(&mut self, uuid: &str) {
        self.windows.remove(uuid);
    }

    #[must_use]
    pub fn list(&self) -> Vec<&PlasmaWindowInfo> {
        self.windows.values().collect()
    }

    #[must_use]
    pub fn active_window(&self) -> Option<&PlasmaWindowInfo> {
        self.windows.values().find(|w| w.active)
    }

    /// Checks whether any visible, non-minimized window on `desktop_id` overlaps `rect` in logical space.
    #[must_use]
    pub fn has_window_overlapping(&self, rect: LogicalRect, desktop_id: Option<&str>) -> bool {
        self.windows.values().any(|w| {
            if w.minimized || w.skip_taskbar {
                return false;
            }
            if let Some(d_id) = desktop_id
                && !w.on_all_desktops
                && !w.virtual_desktops.iter().any(|d| d == d_id)
            {
                return false;
            }
            w.geometry.overlaps(rect)
        })
    }
}
