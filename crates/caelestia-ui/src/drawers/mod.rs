//! Common descriptor-driven drawer-shell architecture (`DrawerDescriptor` + `DrawerRegistry`).
//!
//! `DrawerDescriptor` is the single source of truth; `impl DrawerRegistry` is split by
//! concern across `visibility`, `layout`, `regions`, `interactions`, `blob`, and `exclusions`.

mod blob;
mod exclusions;
mod interactions;
mod layout;
mod regions;
mod visibility;

use std::collections::HashMap;

use caelestia_wayland::InputRect;

pub use exclusions::{ExclusionsState, LogicalRect};

/// Geometry and animation progress of a single drawer panel.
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

/// Screen border frame parameters (`BlobInvertedRect` in `ContentWindow.qml`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BlobInvertedRectSpec {
    pub enabled: bool,
    pub border_left: f32,
    pub border_right: f32,
    pub border_top: f32,
    pub border_bottom: f32,
    pub border_rounding: f32,
    pub overview_vertical_offset: f32,
    pub sdf_border_offset: f32,
}

/// Identifier for standard or custom surfaces/drawers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DrawerId {
    Bar,
    Dock,
    Dashboard,
    Launcher,
    Session,
    Sidebar,
    Osd,
    Notifications,
    Utilities,
    Popouts,
    Overview,
    Custom(&'static str),
}

/// Screen edge / attachment for exclusions, input strips, and drag/hover triggers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawerEdge {
    Top,
    Bottom,
    Left,
    Right,
    Floating,
}

/// Cross-monitor ownership policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawerOwnership {
    PerScreen,
    SingleGlobal,
}

/// Declarative specification of a surface/drawer (`1` descriptor drives all subsystems).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawerDescriptor {
    pub id: DrawerId,
    pub edge: DrawerEdge,
    pub ownership: DrawerOwnership,
    pub enabled: bool,
    pub wants_keyboard: bool,
    pub suppress_on_fullscreen: bool,
    pub is_transient_overlay: bool,
    pub pinnable: bool,
    pub counts_for_notif_room: bool,
    pub in_side_column: bool,
    pub participates_in_blob_group: bool,
    pub reserve_when_open: bool,
    pub exclusive_zone: i32,
    pub hover_thickness: f32,
    pub show_on_hover: bool,
    pub drag_threshold: f32,
    pub radius: f32,
    pub deform_scale: f32,
}

/// Per-screen runtime state of one registered drawer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawerRuntimeState {
    pub open: bool,
    pub pinned: bool,
    pub suspended: bool,
    pub region: PanelRegion,
}

impl Default for DrawerRuntimeState {
    fn default() -> Self {
        Self {
            open: false,
            pinned: false,
            suspended: false,
            region: PanelRegion {
                offset_scale: 1.0,
                ..Default::default()
            },
        }
    }
}

/// Per-screen bar/window geometry needed by registry solvers.
#[derive(Debug, Clone)]
pub struct RegistryScreenContext {
    pub win_width: f32,
    pub win_height: f32,
    pub left_margin: f32,
    pub right_margin: f32,
    pub top_margin: f32,
    pub bottom_margin: f32,
    pub border_thickness: f32,
    pub clamped_border_thickness: f32,
    pub bar_position: String,
    pub bar_clamped_thickness: f32,
    pub bar_island_margin: f32,
    pub bar_is_island: bool,
    pub drag_mask_padding: f32,
    pub overview_hover_top_left: bool,
    pub overview_hover_thickness: f32,
    pub focus_grab_active: bool,
    pub open_dialogs: usize,
    pub has_fullscreen: bool,
    pub actual_fullscreen: bool,
    pub show_over_fullscreen: bool,
    pub osd_active: bool,
    pub context_popout_open: bool,
}

/// Automated multi-screen drawer registry.
#[derive(Debug, Clone, Default)]
pub struct DrawerRegistry {
    pub(self) descriptors: Vec<DrawerDescriptor>,
    pub(self) screens: HashMap<String, HashMap<DrawerId, DrawerRuntimeState>>,
    pub(self) global_owners: HashMap<DrawerId, String>,
}

impl DrawerRegistry {
    /// Creates an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a drawer descriptor (idempotent by `id`).
    pub fn register(&mut self, desc: DrawerDescriptor) {
        if let Some(existing) = self.descriptors.iter_mut().find(|d| d.id == desc.id) {
            *existing = desc;
        } else {
            self.descriptors.push(desc);
        }
    }

    /// Returns all registered descriptors.
    #[must_use]
    pub fn descriptors(&self) -> &[DrawerDescriptor] {
        &self.descriptors
    }

    /// Ensures a screen exists and initializes entries for all registered drawers.
    pub fn ensure_screen(&mut self, screen_name: &str) {
        let map = self.screens.entry(screen_name.to_string()).or_default();
        for desc in &self.descriptors {
            map.entry(desc.id).or_default();
        }
    }

    /// Removes a disconnected screen and clears any global ownership it held.
    pub fn unload_screen(&mut self, screen_name: &str) {
        self.screens.remove(screen_name);
        self.global_owners.retain(|_, owner| owner != screen_name);
    }

    /// Returns immutable runtime state for `(screen, id)`.
    #[must_use]
    pub fn state(&self, screen_name: &str, id: DrawerId) -> Option<&DrawerRuntimeState> {
        self.screens.get(screen_name).and_then(|m| m.get(&id))
    }

    /// Returns mutable runtime state for `(screen, id)`.
    pub fn state_mut(
        &mut self,
        screen_name: &str,
        id: DrawerId,
    ) -> Option<&mut DrawerRuntimeState> {
        self.ensure_screen(screen_name);
        self.screens
            .get_mut(screen_name)
            .and_then(|m| m.get_mut(&id))
    }
}

use caelestia_wayland::InputRect;

pub use exclusions::{ExclusionsState, LogicalRect};

/// Geometry and animation progress of a single drawer panel.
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

/// Screen border frame parameters (`BlobInvertedRect` in `ContentWindow.qml`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BlobInvertedRectSpec {
    pub enabled: bool,
    pub border_left: f32,
    pub border_right: f32,
    pub border_top: f32,
    pub border_bottom: f32,
    pub border_rounding: f32,
    pub overview_vertical_offset: f32,
    pub sdf_border_offset: f32,
}

/// Identifier for standard or custom surfaces/drawers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DrawerId {
    Bar,
    Dock,
    Dashboard,
    Launcher,
    Session,
    Sidebar,
    Osd,
    Notifications,
    Utilities,
    Popouts,
    Overview,
    Custom(&'static str),
}

/// Screen edge / attachment for exclusions, input strips, and drag/hover triggers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawerEdge {
    Top,
    Bottom,
    Left,
    Right,
    Floating,
}

/// Cross-monitor ownership policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawerOwnership {
    PerScreen,
    SingleGlobal,
}

/// Declarative specification of a surface/drawer (`1` descriptor drives all subsystems).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawerDescriptor {
    pub id: DrawerId,
    pub edge: DrawerEdge,
    pub ownership: DrawerOwnership,
    pub enabled: bool,
    pub wants_keyboard: bool,
    pub suppress_on_fullscreen: bool,
    pub is_transient_overlay: bool,
    pub pinnable: bool,
    pub counts_for_notif_room: bool,
    pub in_side_column: bool,
    pub participates_in_blob_group: bool,
    pub reserve_when_open: bool,
    pub exclusive_zone: i32,
    pub hover_thickness: f32,
    pub show_on_hover: bool,
    pub drag_threshold: f32,
    pub radius: f32,
    pub deform_scale: f32,
}

/// Per-screen runtime state of one registered drawer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawerRuntimeState {
    pub open: bool,
    pub pinned: bool,
    pub suspended: bool,
    pub region: PanelRegion,
}

impl Default for DrawerRuntimeState {
    fn default() -> Self {
        Self {
            open: false,
            pinned: false,
            suspended: false,
            region: PanelRegion {
                offset_scale: 1.0,
                ..Default::default()
            },
        }
    }
}

/// Per-screen bar/window geometry needed by registry solvers.
#[derive(Debug, Clone)]
pub struct RegistryScreenContext {
    pub win_width: f32,
    pub win_height: f32,
    pub left_margin: f32,
    pub right_margin: f32,
    pub top_margin: f32,
    pub bottom_margin: f32,
    pub border_thickness: f32,
    pub clamped_border_thickness: f32,
    pub bar_position: String,
    pub bar_clamped_thickness: f32,
    pub bar_island_margin: f32,
    pub bar_is_island: bool,
    pub drag_mask_padding: f32,
    pub overview_hover_top_left: bool,
    pub overview_hover_thickness: f32,
    pub focus_grab_active: bool,
    pub open_dialogs: usize,
    pub has_fullscreen: bool,
    pub actual_fullscreen: bool,
    pub show_over_fullscreen: bool,
    pub osd_active: bool,
    pub context_popout_open: bool,
}

/// Automated multi-screen drawer registry.
#[derive(Debug, Clone, Default)]
pub struct DrawerRegistry {
    pub(self) descriptors: Vec<DrawerDescriptor>,
    pub(self) screens: HashMap<String, HashMap<DrawerId, DrawerRuntimeState>>,
    pub(self) global_owners: HashMap<DrawerId, String>,
}

impl DrawerRegistry {
    /// Creates an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a drawer descriptor (idempotent by `id`).
    pub fn register(&mut self, desc: DrawerDescriptor) {
        if let Some(existing) = self.descriptors.iter_mut().find(|d| d.id == desc.id) {
            *existing = desc;
        } else {
            self.descriptors.push(desc);
        }
    }

    /// Returns all registered descriptors.
    #[must_use]
    pub fn descriptors(&self) -> &[DrawerDescriptor] {
        &self.descriptors
    }

    /// Ensures a screen exists and initializes entries for all registered drawers.
    pub fn ensure_screen(&mut self, screen_name: &str) {
        let map = self.screens.entry(screen_name.to_string()).or_default();
        for desc in &self.descriptors {
            map.entry(desc.id).or_default();
        }
    }

    /// Removes a disconnected screen and clears any global ownership it held.
    pub fn unload_screen(&mut self, screen_name: &str) {
        self.screens.remove(screen_name);
        self.global_owners.retain(|_, owner| owner != screen_name);
    }

    /// Returns immutable runtime state for `(screen, id)`.
    #[must_use]
    pub fn state(&self, screen_name: &str, id: DrawerId) -> Option<&DrawerRuntimeState> {
        self.screens.get(screen_name).and_then(|m| m.get(&id))
    }

    /// Returns mutable runtime state for `(screen, id)`.
    pub fn state_mut(&mut self, screen_name: &str, id: DrawerId) -> Option<&mut DrawerRuntimeState> {
        self.ensure_screen(screen_name);
        self.screens.get_mut(screen_name).and_then(|m| m.get_mut(&id))
    }
}
