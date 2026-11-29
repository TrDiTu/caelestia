//! Headless integration tests for `caelestia-ui` public APIs and WGSL shaders.

use caelestia_config::schema::ConfigRoot;
use caelestia_config::theme::Scheme;
use caelestia_core::ipc::IpcRequest;
use caelestia_ui::shaders::{AMBIENT_GLOW_WGSL, BLOB_RECT_WGSL};
use caelestia_ui::state::{PanelKind, ShellMsg, ShellState};
use caelestia_ui::theme::UiTheme;
use caelestia_wayland::{Anchor, BridgeCommand};

#[test]
fn wgsl_shaders_parse_and_validate_headlessly() -> Result<(), Box<dyn std::error::Error>> {
    for (name, src) in [
        ("blob_rect.wgsl", BLOB_RECT_WGSL),
        ("ambient_glow.wgsl", AMBIENT_GLOW_WGSL),
    ] {
        let module = naga::front::wgsl::parse_str(src)
            .map_err(|e| format!("{name} WGSL parse failed: {e:?}"))?;
        let mut validator = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        );
        validator
            .validate(&module)
            .map_err(|e| format!("{name} WGSL validation failed: {e:?}"))?;
    }
    Ok(())
}

#[test]
fn shell_state_honors_config_geometry_and_lazy_surfaces() {
    let mut cfg = ConfigRoot::default();
    cfg.bar.position = "top".to_string();
    cfg.notifs.max_notifs = 25;

    let bar_spec = PanelKind::Bar.default_spec(&cfg);
    assert!(bar_spec.anchor.contains(Anchor::TOP));

    let mut state = ShellState::new(cfg, Scheme::fallback_dark());
    assert!(state.open_panels.contains(&PanelKind::Bar));
    assert!(!state.open_panels.contains(&PanelKind::Launcher));

    let open_cmds = state.update(ShellMsg::TogglePanel(PanelKind::Launcher));
    assert!(matches!(
        open_cmds.as_slice(),
        [BridgeCommand::CreateSurface(_)]
    ));

    let (resp, msg) = state.handle_ipc_query(&IpcRequest::Call {
        target: "launcher".into(),
        method: "toggle".into(),
        args: Vec::new(),
    });
    assert!(resp.ok);
    assert!(matches!(msg, Some(ShellMsg::IpcCommand(_))));
}

#[test]
fn ui_theme_adapts_dpi_and_scheme() {
    let cfg = ConfigRoot::default();
    let theme = UiTheme::from_config(Scheme::fallback_dark(), &cfg).with_dpi(144.0);
    assert!((theme.body_size_px() - 28.0).abs() < 0.01);
    let _ = theme.to_iced_theme();
}

#[test]
fn changing_language_in_config_toml_reloads_ui_translations()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let cfg_path = dir.path().join("config.toml");
    std::fs::write(&cfg_path, "[general]\nlanguage = \"es\"\n")?;

    let store = caelestia_config::ConfigStore::from_path(&cfg_path);
    let (cfg, report) = store.load_or_default()?;
    assert!(report.is_empty());

    let trans_dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shell/translations");
    let mut state = ShellState::new(cfg, Scheme::fallback_dark()).with_translations_dir(&trans_dir);
    assert_eq!(state.translations.tr("AboutPage", "About"), "Acerca de");

    std::fs::write(&cfg_path, "[general]\nlanguage = \"fr\"\n")?;
    let (reloaded, reload_report) = store.load_or_default()?;
    assert!(reload_report.is_empty());
    let cmds = state.update(ShellMsg::ConfigReloaded(Box::new(reloaded)));
    assert!(!cmds.is_empty());
    assert_eq!(state.translations.tr("AboutPage", "About"), "À propos");
    Ok(())
}
