//! `ShellApp` implementing [`caelestia_wayland::ShellProgram`] over [`ShellState`].

use caelestia_wayland::{
    BridgeCommand, BridgeHandle, Element, LayerSurfaceSpec, Renderer, ShellProgram, SurfaceId,
};
use iced_widget::Space;

use crate::state::{ShellMsg, ShellState};

pub struct ShellApp {
    pub state: ShellState,
    handle: Option<BridgeHandle<ShellMsg>>,
}

impl ShellApp {
    #[must_use]
    pub const fn new(state: ShellState) -> Self {
        Self {
            state,
            handle: None,
        }
    }

    #[must_use]
    pub fn bridge_handle(&self) -> Option<&BridgeHandle<ShellMsg>> {
        self.handle.as_ref()
    }
}

impl ShellProgram for ShellApp {
    type Message = ShellMsg;
    type Theme = iced_core::Theme;

    fn boot(&mut self) -> Vec<LayerSurfaceSpec> {
        self.state.boot_specs()
    }

    fn on_boot(&mut self, handle: BridgeHandle<Self::Message>) {
        self.handle = Some(handle);
    }

    fn update(&mut self, msg: Self::Message) -> Vec<BridgeCommand> {
        self.state.update(msg)
    }

    fn theme(&self, _surface: SurfaceId) -> Self::Theme {
        self.state.theme.to_iced_theme()
    }

    fn view(&self, _surface: SurfaceId) -> Element<'_, Self::Message, Self::Theme, Renderer> {
        Space::new().into()
    }
}
