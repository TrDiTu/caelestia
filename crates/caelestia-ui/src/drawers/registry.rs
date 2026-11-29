//! Automated descriptor-driven drawer registry (`DrawerDescriptor` + `DrawerRegistry`)
//! proved equivalent to the 5-file drawer architecture (`visibilities`, `exclusions`,
//! `panels`, `regions`, `interactions`, `blob_group`).

use std::collections::HashMap;

use caelestia_wayland::{BlurRect, InputRect, KeyboardInteractivity, Layer};
use iced_core::Color;

use crate::shaders::{BlobGroupUniforms, BlobRectUniform, MAX_BLOB_RECTS};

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

/// Identifier for standard or custom drawers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DrawerId {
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

/// Screen edge / attachment for input strips and drag gestures.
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

/// Declarative specification of a drawer (`1` descriptor drives all 5 drawer subsystems).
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
    descriptors: Vec<DrawerDescriptor>,
    screens: HashMap<String, HashMap<DrawerId, DrawerRuntimeState>>,
    global_owners: HashMap<DrawerId, String>,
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

    /// Opens or closes a drawer, enforcing `SingleGlobal` vs `PerScreen` ownership.
    pub fn set_open(&mut self, screen_name: &str, id: DrawerId, open: bool) {
        let Some(desc) = self.descriptors.iter().find(|d| d.id == id).copied() else {
            return;
        };
        if !desc.enabled && open {
            return;
        }
        self.ensure_screen(screen_name);
        match desc.ownership {
            DrawerOwnership::PerScreen => {
                if let Some(st) = self.state_mut(screen_name, id) {
                    st.open = open;
                }
            }
            DrawerOwnership::SingleGlobal => {
                if open {
                    for (name, map) in &mut self.screens {
                        if let Some(st) = map.get_mut(&id) {
                            st.open = name == screen_name;
                        }
                    }
                    self.global_owners.insert(id, screen_name.to_string());
                } else if self.global_owners.get(&id).map(String::as_str) == Some(screen_name) {
                    if let Some(st) = self.state_mut(screen_name, id) {
                        st.open = false;
                    }
                    self.global_owners.remove(&id);
                }
            }
        }
    }

    /// Returns `true` when a `SingleGlobal` drawer is open on a *different* screen.
    #[must_use]
    pub fn foreign_global_open(&self, screen_name: &str, id: DrawerId) -> bool {
        self.global_owners
            .get(&id)
            .is_some_and(|owner| owner != screen_name)
    }

    /// Applies fullscreen suppression across all registered drawers on `screen_name`.
    pub fn set_fullscreen(&mut self, screen_name: &str, actual_fullscreen: bool) {
        self.ensure_screen(screen_name);
        for desc in &self.descriptors {
            if let Some(map) = self.screens.get_mut(screen_name)
                && let Some(st) = map.get_mut(&desc.id)
            {
                if actual_fullscreen {
                    if desc.pinnable && st.open && st.pinned {
                        st.suspended = true;
                        st.open = false;
                    }
                    if desc.suppress_on_fullscreen {
                        st.open = false;
                        if desc.ownership == DrawerOwnership::SingleGlobal
                            && self.global_owners.get(&desc.id).map(String::as_str)
                                == Some(screen_name)
                        {
                            self.global_owners.remove(&desc.id);
                        }
                    }
                } else if desc.pinnable && st.suspended {
                    st.suspended = false;
                    if st.pinned {
                        st.open = true;
                    }
                }
            }
        }
    }

    /// Returns `true` when any transient overlay drawer is open on `screen_name`.
    #[must_use]
    pub fn transient_overlay_open(&self, screen_name: &str) -> bool {
        let Some(map) = self.screens.get(screen_name) else {
            return false;
        };
        self.descriptors.iter().any(|desc| {
            desc.enabled
                && desc.is_transient_overlay
                && (map.get(&desc.id).is_some_and(|s| s.open)
                    || (desc.ownership == DrawerOwnership::SingleGlobal
                        && self.global_owners.contains_key(&desc.id)))
        })
    }

    /// Returns `true` when outside clicks should pass through (`sidebar_passthrough`).
    #[must_use]
    pub fn sidebar_passthrough(&self, screen_name: &str, open_dialogs: usize) -> bool {
        let Some(map) = self.screens.get(screen_name) else {
            return false;
        };
        let has_pinnable_open = self.descriptors.iter().any(|desc| {
            desc.pinnable
                && map
                    .get(&desc.id)
                    .is_some_and(|s| s.open && (s.pinned || open_dialogs > 0))
        });
        has_pinnable_open && !self.transient_overlay_open(screen_name)
    }

    /// Computes remaining vertical space below open `counts_for_notif_room` drawers.
    #[must_use]
    pub fn notif_room(&self, screen_name: &str, ctx: &RegistryScreenContext) -> f32 {
        let mut lowest = 0.0_f32;
        if let Some(map) = self.screens.get(screen_name) {
            for desc in &self.descriptors {
                if desc.counts_for_notif_room
                    && let Some(st) = map.get(&desc.id)
                    && st.region.is_open()
                {
                    lowest = lowest.max(st.region.y + st.region.height);
                }
            }
        }
        (ctx.win_height - ctx.top_margin - ctx.bottom_margin - lowest).max(0.0)
    }

    /// Computes shared `side_column_width` across `in_side_column` drawers.
    #[must_use]
    pub fn side_column_width(&self, screen_name: &str) -> f32 {
        let mut max_w = 0.0_f32;
        if let Some(map) = self.screens.get(screen_name) {
            for desc in &self.descriptors {
                if desc.in_side_column
                    && let Some(st) = map.get(&desc.id)
                    && st.region.visible
                {
                    max_w = max_w.max(st.region.width * st.region.shown_fraction());
                }
            }
        }
        max_w
    }

    /// Returns `true` when any open drawer requests keyboard focus.
    #[must_use]
    pub fn wants_keyboard(&self, screen_name: &str) -> bool {
        let Some(map) = self.screens.get(screen_name) else {
            return false;
        };
        self.descriptors.iter().any(|desc| {
            desc.enabled
                && desc.wants_keyboard
                && map.get(&desc.id).is_some_and(|st| st.region.is_open())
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

    /// Solves compositor `InputMaskMode` generically across all registered descriptors.
    #[must_use]
    pub fn solve_input_mask(
        &self,
        screen_name: &str,
        ctx: &RegistryScreenContext,
    ) -> InputMaskMode {
        let has_open_overlay = ctx.focus_grab_active
            || self.transient_overlay_open(screen_name)
            || self.descriptors.iter().any(|d| {
                d.pinnable && d.enabled && self.state(screen_name, d.id).is_some_and(|s| s.open)
            });
        let captures_overlay_input = has_open_overlay || ctx.context_popout_open;
        let passthrough = self.sidebar_passthrough(screen_name, ctx.open_dialogs);

        if captures_overlay_input && !passthrough {
            return InputMaskMode::FullScreen;
        }
        if ctx.has_fullscreen {
            return InputMaskMode::Empty;
        }

        let bt = if ctx.bar_is_island {
            0.0
        } else {
            ctx.border_thickness
        };
        let ct = if ctx.bar_is_island {
            0.0
        } else {
            ctx.clamped_border_thickness
        };
        let bar_edge = |edge: &str| -> f32 {
            if ctx.bar_position == edge {
                ctx.bar_clamped_thickness + ctx.bar_island_margin
            } else {
                ct
            }
        };

        let mut rects = Vec::with_capacity(self.descriptors.len() + 6);
        let pad = ctx.drag_mask_padding.max(0.0);
        push_rect(&mut rects, 0.0, 0.0, bar_edge("left") + pad, ctx.win_height);
        push_rect(
            &mut rects,
            ctx.win_width - bar_edge("right") - pad,
            0.0,
            bar_edge("right") + pad,
            ctx.win_height,
        );
        push_rect(&mut rects, 0.0, 0.0, ctx.win_width, bar_edge("top") + pad);
        push_rect(
            &mut rects,
            0.0,
            ctx.win_height - bar_edge("bottom") - pad,
            ctx.win_width,
            bar_edge("bottom") + pad,
        );

        if let Some(map) = self.screens.get(screen_name) {
            for desc in &self.descriptors {
                if !desc.enabled {
                    continue;
                }
                let Some(st) = map.get(&desc.id) else {
                    continue;
                };
                let r = &st.region;
                let shown = r.shown_fraction();
                match desc.edge {
                    DrawerEdge::Top => {
                        let extra = if desc.show_on_hover {
                            bt.max(desc.hover_thickness)
                        } else {
                            0.0
                        };
                        let h = r.height * shown + extra;
                        push_rect(&mut rects, ctx.left_margin + r.x, 0.0, r.width, h);
                    }
                    DrawerEdge::Bottom => {
                        let extra = if desc.show_on_hover {
                            bt.max(desc.hover_thickness)
                        } else {
                            0.0
                        };
                        let shown_h = r.height * shown;
                        let h = shown_h
                            + extra
                            + if shown_h > 0.0 {
                                ctx.bottom_margin
                            } else {
                                0.0
                            };
                        push_rect(
                            &mut rects,
                            ctx.left_margin + r.x,
                            ctx.win_height - h,
                            r.width,
                            h,
                        );
                    }
                    DrawerEdge::Right => {
                        if r.is_open() || desc.show_on_hover {
                            let extra = if desc.show_on_hover {
                                bt.max(desc.hover_thickness)
                            } else {
                                bt
                            };
                            let w = r.width * shown + extra;
                            let x = if ctx.bar_position == "right" {
                                0.0
                            } else {
                                ctx.win_width - w
                            };
                            push_rect(&mut rects, x, ctx.top_margin + r.y, w, r.height);
                        }
                    }
                    DrawerEdge::Left => {
                        if r.is_open() || desc.show_on_hover {
                            let extra = if desc.show_on_hover {
                                bt.max(desc.hover_thickness)
                            } else {
                                bt
                            };
                            let w = r.width * shown + extra;
                            push_rect(&mut rects, 0.0, ctx.top_margin + r.y, w, r.height);
                        }
                    }
                    DrawerEdge::Floating => {
                        if r.visible && r.is_open() {
                            push_rect(
                                &mut rects,
                                ctx.left_margin + r.x,
                                ctx.top_margin + r.y,
                                r.width * shown,
                                r.height,
                            );
                        }
                    }
                }
            }
        }

        if ctx.overview_hover_top_left {
            push_rect(
                &mut rects,
                0.0,
                0.0,
                ctx.overview_hover_thickness,
                ctx.overview_hover_thickness,
            );
        }

        InputMaskMode::Regions(rects)
    }

    /// Collects `BlurRect`s for all visible, open drawers on `screen_name`.
    #[must_use]
    pub fn solve_blur_rects(
        &self,
        screen_name: &str,
        ctx: &RegistryScreenContext,
    ) -> Vec<BlurRect> {
        let mut out = Vec::with_capacity(self.descriptors.len());
        let Some(map) = self.screens.get(screen_name) else {
            return out;
        };
        for desc in &self.descriptors {
            if !desc.enabled {
                continue;
            }
            if let Some(st) = map.get(&desc.id) {
                let r = &st.region;
                if r.visible && r.is_open() && r.width > 0.0 && r.height > 0.0 {
                    out.push(BlurRect {
                        x: (ctx.left_margin + r.x).round() as i32,
                        y: (ctx.top_margin + r.y).round() as i32,
                        width: r.width.round() as i32,
                        height: r.height.round() as i32,
                    });
                }
            }
        }
        out
    }

    /// Evaluates an edge drag `(start_x, start_y) -> (cur_x, cur_y)` for any registered drawer.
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
            match desc.edge {
                DrawerEdge::Top => {
                    if sy <= ctx.bar_clamped_thickness + 8.0
                        && dy >= desc.drag_threshold
                        && !is_open
                    {
                        return Some((desc.id, true));
                    }
                    if is_open && dy <= -desc.drag_threshold {
                        return Some((desc.id, false));
                    }
                }
                DrawerEdge::Bottom => {
                    if sy >= ctx.win_height - ctx.bar_clamped_thickness - 8.0
                        && dy <= -desc.drag_threshold
                        && !is_open
                    {
                        return Some((desc.id, true));
                    }
                    if is_open && dy >= desc.drag_threshold {
                        return Some((desc.id, false));
                    }
                }
                DrawerEdge::Right => {
                    if sx >= ctx.win_width - ctx.bar_clamped_thickness - 8.0
                        && dx <= -desc.drag_threshold
                        && !is_open
                    {
                        return Some((desc.id, true));
                    }
                    if is_open && dx >= desc.drag_threshold {
                        return Some((desc.id, false));
                    }
                }
                DrawerEdge::Left => {
                    if sx <= ctx.bar_clamped_thickness + 8.0
                        && dx >= desc.drag_threshold
                        && !is_open
                    {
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

    /// Packs up to `MAX_BLOB_RECTS` (`16`) open drawers into fixed-size `BlobGroupUniforms`.
    #[must_use]
    pub fn to_blob_uniforms(
        &self,
        screen_name: &str,
        ctx: &RegistryScreenContext,
        color: Color,
        smoothing: f32,
        inverted: BlobInvertedRectSpec,
    ) -> BlobGroupUniforms {
        let mut rects = [BlobRectUniform {
            bounds: [0.0; 4],
            radii: [0.0; 4],
            deform: [0.0; 4],
        }; MAX_BLOB_RECTS];
        let mut count = 0usize;

        if let Some(map) = self.screens.get(screen_name) {
            for desc in &self.descriptors {
                if count >= MAX_BLOB_RECTS {
                    break;
                }
                if !desc.enabled || !desc.participates_in_blob_group {
                    continue;
                }
                if let Some(st) = map.get(&desc.id) {
                    let r = &st.region;
                    if r.visible && r.is_open() && r.width > 0.0 && r.height > 0.0 {
                        rects[count] = BlobRectUniform {
                            bounds: [
                                ctx.left_margin + r.x,
                                ctx.top_margin + r.y,
                                r.width,
                                r.height,
                            ],
                            radii: [r.radius; 4],
                            deform: [r.deform_scale, 0.0, 0.0, 0.0],
                        };
                        count += 1;
                    }
                }
            }
        }

        BlobGroupUniforms {
            screen_size: [ctx.win_width, ctx.win_height],
            smoothing,
            rect_count: count as u32,
            color: [color.r, color.g, color.b, color.a],
            inverted_borders: [
                inverted.border_left,
                inverted.border_right,
                inverted.border_top,
                inverted.border_bottom,
            ],
            inverted_params: [
                inverted.border_rounding,
                if inverted.enabled { 1.0 } else { 0.0 },
                inverted.overview_vertical_offset,
                inverted.sdf_border_offset,
            ],
            rects,
        }
    }
}

fn push_rect(out: &mut Vec<InputRect>, x: f32, y: f32, w: f32, h: f32) {
    if !x.is_finite() || !y.is_finite() || !w.is_finite() || !h.is_finite() {
        return;
    }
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
