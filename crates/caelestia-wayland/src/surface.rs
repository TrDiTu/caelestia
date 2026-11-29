//! Multi-monitor layer-shell specification and KWin `ext_background_effect_manager_v1` blur.

#![forbid(unsafe_code)]

use smithay_client_toolkit::background_effect::BackgroundEffectState;
use smithay_client_toolkit::compositor::{CompositorState, Region};
use smithay_client_toolkit::globals::GlobalData;
use smithay_client_toolkit::shell::wlr_layer::{Anchor, KeyboardInteractivity, Layer};
use wayland_client::protocol::wl_surface;
use wayland_client::{Dispatch, QueueHandle};
use wayland_protocols::ext::background_effect::v1::client::ext_background_effect_surface_v1::ExtBackgroundEffectSurfaceV1;

/// Logical identifier for a shell layer-surface managed by the bridge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SurfaceId(pub u64);

/// Logical pixel rectangle inside a surface to blur via KWin's background effect protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlurRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// Logical pixel rectangle inside a surface that accepts pointer/touch input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// Target monitor selection for a layer-shell surface.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum OutputTarget {
    /// Let the compositor choose the active output.
    #[default]
    Auto,
    /// Bind to the monitor matching `OutputInfo::name` (e.g. `"DP-1"`, `"eDP-1"`).
    Named(String),
}

/// Declarative configuration for spawning or updating a layer-shell surface.
#[derive(Debug, Clone)]
pub struct LayerSurfaceSpec {
    pub id: SurfaceId,
    pub output: OutputTarget,
    pub layer: Layer,
    pub anchor: Anchor,
    pub size: (u32, u32),
    pub exclusive_zone: i32,
    pub margin: (i32, i32, i32, i32),
    pub keyboard_interactivity: KeyboardInteractivity,
    pub namespace: String,
    pub visible: bool,
    pub blur_regions: Vec<BlurRect>,
    /// `None` accepts input everywhere; `Some(rects)` restricts input to `rects` (empty = click-through).
    pub input_regions: Option<Vec<InputRect>>,
}

impl Default for LayerSurfaceSpec {
    fn default() -> Self {
        Self {
            id: SurfaceId(0),
            output: OutputTarget::Auto,
            layer: Layer::Top,
            anchor: Anchor::TOP | Anchor::LEFT | Anchor::RIGHT,
            size: (0, 36),
            exclusive_zone: 0,
            margin: (0, 0, 0, 0),
            keyboard_interactivity: KeyboardInteractivity::None,
            namespace: "caelestia-shell".to_string(),
            visible: true,
            blur_regions: Vec::new(),
            input_regions: None,
        }
    }
}

/// Applies `wl_surface.set_input_region` (`None` = full surface, `Some(rects)` = masked).
pub fn apply_input_regions(
    compositor_state: &CompositorState,
    wl_surface: &wl_surface::WlSurface,
    regions: Option<&[InputRect]>,
) {
    let Some(rects) = regions else {
        wl_surface.set_input_region(None);
        return;
    };
    let Ok(region) = Region::new(compositor_state) else {
        return;
    };
    for r in rects {
        if r.width > 0 && r.height > 0 {
            region.add(r.x, r.y, r.width, r.height);
        }
    }
    wl_surface.set_input_region(Some(region.wl_region()));
}

/// Applies or clears selective `ext_background_effect_surface_v1` blur regions on a `wl_surface`.
pub fn apply_blur_regions<D>(
    compositor_state: &CompositorState,
    bg_state: &BackgroundEffectState,
    blur_surface: &mut Option<ExtBackgroundEffectSurfaceV1>,
    wl_surface: &wl_surface::WlSurface,
    regions: &[BlurRect],
    visible: bool,
    qh: &QueueHandle<D>,
) where
    D: Dispatch<ExtBackgroundEffectSurfaceV1, GlobalData> + 'static,
{
    if !visible || regions.is_empty() {
        if let Some(effect) = blur_surface.take() {
            effect.set_blur_region(None);
            effect.destroy();
        }
        return;
    }

    if blur_surface.is_none() {
        let Ok(effect) = bg_state.get_background_effect(wl_surface, qh) else {
            return;
        };
        *blur_surface = Some(effect);
    }

    let Some(effect) = blur_surface.as_ref() else {
        return;
    };

    let Ok(region) = Region::new(compositor_state) else {
        return;
    };
    for r in regions {
        if r.width > 0 && r.height > 0 {
            region.add(r.x, r.y, r.width, r.height);
        }
    }
    effect.set_blur_region(Some(region.wl_region()));
}
