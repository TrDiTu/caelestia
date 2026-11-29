//! Material 3 theme bridge, WGSL shaders, and Elm/MVU shell state coordinator.

pub mod app;
pub mod assets;
pub mod components;
pub mod drawers;
pub mod shaders;
pub mod state;
pub mod surfaces;
pub mod theme;

pub const CRATE_NAME: &str = "caelestia-ui";

#[cfg(test)]
mod tests {
    use super::CRATE_NAME;
    use crate::shaders::{BlobUniforms, GlowUniforms};
    use crate::state::{PanelKind, ShellMsg, ShellState};
    use crate::theme::{UiTheme, hex_to_color};
    use caelestia_config::schema::ConfigRoot;
    use caelestia_config::theme::Scheme;
    use caelestia_core::ipc::IpcRequest;
    use caelestia_wayland::BridgeCommand;

    #[test]
    fn crate_metadata_and_shader_layouts_are_valid() {
        assert_eq!(CRATE_NAME, "caelestia-ui");
        assert_eq!(std::mem::size_of::<BlobUniforms>(), 48);
        assert_eq!(std::mem::size_of::<GlowUniforms>(), 48);
        assert!(hex_to_color("#ffb4a5", 1.0).is_some());
        assert!(hex_to_color("bad", 1.0).is_none());
    }

    #[test]
    fn ui_theme_adapts_scheme_and_tokens() {
        let theme = UiTheme::from_config(Scheme::fallback_dark(), &ConfigRoot::default());
        assert!(theme.is_dark());
        let _ = theme.to_iced_theme();
    }

    #[test]
    fn shell_state_enforces_lazy_surfaces_and_ipc_routing() {
        let mut state = ShellState::new(ConfigRoot::default(), Scheme::fallback_dark());
        assert!(state.open_panels.contains(&PanelKind::Bar));
        assert!(!state.open_panels.contains(&PanelKind::Launcher));

        let cmds = state.update(ShellMsg::TogglePanel(PanelKind::Launcher));
        assert!(matches!(cmds.as_slice(), [BridgeCommand::CreateSurface(_)]));

        let close_cmds = state.update(ShellMsg::ClosePanel(PanelKind::Launcher));
        assert!(matches!(
            close_cmds.as_slice(),
            [
                BridgeCommand::UpdateBlur { visible: false, .. },
                BridgeCommand::CloseSurface(_)
            ]
        ));

        let (resp, msg) = state.handle_ipc_query(&IpcRequest::Call {
            target: "launcher".into(),
            method: "toggle".into(),
            args: Vec::new(),
        });
        assert!(resp.ok);
        assert!(msg.is_some());
    }
}
