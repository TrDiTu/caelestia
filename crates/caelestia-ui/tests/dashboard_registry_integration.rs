//! End-to-end integration tests for `Dashboard` + `DrawerRegistry` + `ShellState` + `ShellApp`.

use caelestia_config::schema::ConfigRoot;
use caelestia_config::theme::Scheme;
use caelestia_core::ipc::IpcRequest;
use caelestia_ui::app::ShellApp;
use caelestia_ui::drawers::registry::DrawerId;
use caelestia_ui::state::{PanelKind, ShellMsg, ShellState};
use caelestia_ui::surfaces::dashboard::DashboardTab;
use caelestia_wayland::{BridgeCommand, KeyboardInteractivity, ShellProgram};

#[test]
fn dashboard_lifecycle_via_shell_state_and_drawer_registry() {
    let cfg = ConfigRoot::default();
    let mut state = ShellState::new(cfg, Scheme::fallback_dark());

    // 1. Registered in DrawerRegistry, initially closed
    assert!(!state.open_panels.contains(&PanelKind::Dashboard));
    assert!(!state.drawer_registry.wants_keyboard("default"));
    assert_eq!(
        state.drawer_registry.keyboard_interactivity("default"),
        KeyboardInteractivity::None
    );
    assert!(state.drawer_blur_rects(1920.0, 1080.0).is_empty());
    assert_eq!(state.dashboard_blob_uniforms(1920.0, 1080.0).rect_count, 0);

    // 2. IPC "dashboard toggle" opens Dashboard -> CreateSurface + UpdateBlur + DrawerRegistry sync
    let (resp, msg) = state.handle_ipc_query(&IpcRequest::Call {
        target: "dashboard".into(),
        method: "toggle".into(),
        args: Vec::new(),
    });
    assert!(resp.ok);
    let cmds = match msg {
        Some(m) => state.update(m),
        None => panic!("expected IPC ShellMsg"),
    };
    assert!(
        cmds.iter()
            .any(|c| matches!(c, BridgeCommand::CreateSurface(_)))
    );
    assert!(
        cmds.iter()
            .any(|c| matches!(c, BridgeCommand::UpdateBlur { visible: true, .. }))
    );
    assert!(state.open_panels.contains(&PanelKind::Dashboard));
    assert_eq!(
        state.drawer_registry.keyboard_interactivity("default"),
        KeyboardInteractivity::OnDemand
    );
    assert_eq!(state.drawer_blur_rects(1920.0, 1080.0).len(), 1);
    assert_eq!(state.dashboard_blob_uniforms(1920.0, 1080.0).rect_count, 1);

    // 3. Fullscreen suppresses Dashboard in DrawerRegistry
    state.drawer_registry.set_fullscreen("default", true);
    assert_eq!(
        state
            .drawer_registry
            .state("default", DrawerId::Dashboard)
            .map(|s| s.open),
        Some(false)
    );

    // 4. Closing Dashboard emits UpdateBlur(false) + CloseSurface and clears BlobGroupUniforms
    let close_cmds = state.update(ShellMsg::ClosePanel(PanelKind::Dashboard));
    assert!(close_cmds.iter().any(
        |c| matches!(c, BridgeCommand::CloseSurface(id) if *id == PanelKind::Dashboard.surface_id())
    ));
    assert!(state.drawer_blur_rects(1920.0, 1080.0).is_empty());
    assert_eq!(state.dashboard_blob_uniforms(1920.0, 1080.0).rect_count, 0);
}

#[test]
fn shell_app_renders_dashboard_and_switches_all_tabs() {
    let state = ShellState::new(ConfigRoot::default(), Scheme::fallback_dark());
    let mut app = ShellApp::new(state);
    let _ = app.update(ShellMsg::OpenPanel(PanelKind::Dashboard));

    for (idx, expected) in [
        DashboardTab::Dash,
        DashboardTab::Media,
        DashboardTab::Performance,
        DashboardTab::Weather,
        DashboardTab::Notes,
    ]
    .into_iter()
    .enumerate()
    {
        let cmds = app.update(ShellMsg::SelectDashboardTab(idx));
        assert!(matches!(
            cmds.as_slice(),
            [BridgeCommand::RequestRedraw(id)] if *id == PanelKind::Dashboard.surface_id()
        ));
        assert_eq!(app.state.dashboard.active_tab, expected);
        let _view = app.view(PanelKind::Dashboard.surface_id());
    }
}
