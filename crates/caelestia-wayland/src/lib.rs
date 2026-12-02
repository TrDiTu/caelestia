//! Zero-fork Wayland <-> `iced_wgpu` layer-shell bridge and KWin protocol integration.

mod events;
mod input;
pub mod kwin;
mod runner;
mod surface;
mod wsi;

use thiserror::Error;

pub const CRATE_NAME: &str = "caelestia-wayland";

pub use events::BridgeHandle;
pub use iced_core::Element;
pub use iced_wgpu::Renderer;
pub use input::{translate_key_event, translate_modifiers, translate_pointer_event};
pub use runner::run_bridge;
pub use smithay_client_toolkit::shell::wlr_layer::{Anchor, KeyboardInteractivity, Layer};
pub use surface::{BlurRect, InputRect, LayerSurfaceSpec, OutputTarget, SurfaceId};

/// Pointer event snapshot forwarded to [`ShellProgram::on_pointer_event`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PointerEventSnapshot {
    Motion { pos: (f32, f32) },
    Press { pos: (f32, f32), button: u32 },
    Release { pos: (f32, f32), button: u32 },
    Leave,
}

/// Commands returned by [`ShellProgram::update`] to mutate bridge surfaces or exit.
#[derive(Debug, Clone)]
pub enum BridgeCommand {
    CreateSurface(LayerSurfaceSpec),
    UpdateBlur {
        id: SurfaceId,
        regions: Vec<BlurRect>,
        visible: bool,
    },
    UpdateInputRegion {
        id: SurfaceId,
        regions: Option<Vec<InputRect>>,
    },
    UpdateLayer {
        id: SurfaceId,
        layer: Layer,
    },
    UpdateKeyboardInteractivity {
        id: SurfaceId,
        interactivity: KeyboardInteractivity,
    },
    UpdateGeometry {
        id: SurfaceId,
        size: (u32, u32),
        margin: (i32, i32, i32, i32),
        exclusive_zone: i32,
    },
    RequestRedraw(SurfaceId),
    SetAnimationActive {
        id: SurfaceId,
        active: bool,
    },
    CloseSurface(SurfaceId),
    Exit,
}

/// Trait implemented by shell UI applications running on top of the Wayland bridge.
pub trait ShellProgram {
    type Message: Send + 'static;
    type Theme;

    fn boot(&mut self) -> Vec<LayerSurfaceSpec>;
    /// Called once after `calloop` starts with a [`BridgeHandle`] for background wakeups.
    fn on_boot(&mut self, _handle: BridgeHandle<Self::Message>) {}
    fn update(&mut self, msg: Self::Message) -> Vec<BridgeCommand>;
    fn theme(&self, surface: SurfaceId) -> Self::Theme;
    fn view(&self, surface: SurfaceId) -> Element<'_, Self::Message, Self::Theme, Renderer>;

    /// Called when a Wayland pointer event arrives on `surface`.
    fn on_pointer_event(
        &mut self,
        _surface: SurfaceId,
        _event: &PointerEventSnapshot,
    ) -> Vec<BridgeCommand> {
        Vec::new()
    }

    /// Called when compositor output geometry updates.
    fn on_output_changed(
        &mut self,
        _output_name: &str,
        _width: u32,
        _height: u32,
        _scale: i32,
    ) -> Vec<BridgeCommand> {
        Vec::new()
    }

    /// Called on compositor `wl_surface.frame` callback while animation is active for `surface`.
    fn on_frame(&mut self, _surface: SurfaceId, _now: std::time::Instant) -> Vec<BridgeCommand> {
        Vec::new()
    }

    /// Called after a surface frame is presented to Wayland.
    fn on_presented(&mut self, _surface: SurfaceId) -> Vec<BridgeCommand> {
        Vec::new()
    }
}

/// Errors returned while initializing or running the Wayland <-> `iced_wgpu` bridge.
#[derive(Debug, Error)]
pub enum BridgeError {
    #[error("Wayland connection error: {0}")]
    Connect(#[from] wayland_client::ConnectError),
    #[error("Wayland global error: {0}")]
    Global(#[from] wayland_client::globals::GlobalError),
    #[error("Wayland bind error: {0}")]
    Bind(#[from] wayland_client::globals::BindError),
    #[error("calloop error: {0}")]
    Calloop(#[from] calloop::Error),
    #[error("calloop Wayland source insert error: {0}")]
    WaylandInsert(String),
    #[error("iced_wgpu compositor error: {0}")]
    Compositor(#[from] iced_wgpu::window::compositor::Error),
    #[error("invalid Wayland display or surface pointer")]
    NullHandle,
}

#[cfg(test)]
mod tests {
    use super::{CRATE_NAME, LayerSurfaceSpec};

    #[test]
    fn crate_metadata_and_defaults_are_valid() {
        assert_eq!(CRATE_NAME, "caelestia-wayland");
        let spec = LayerSurfaceSpec::default();
        assert_eq!(spec.namespace, "caelestia-shell");
        assert!(spec.visible);
    }
}
