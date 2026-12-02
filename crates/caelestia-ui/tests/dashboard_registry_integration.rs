//! End-to-end integration tests for `Dashboard` + `DrawerRegistry` + `ShellState` + `ShellApp`.

use std::time::{Duration, Instant};

use caelestia_config::schema::ConfigRoot;
use caelestia_config::theme::Scheme;
use caelestia_core::ipc::IpcRequest;
use caelestia_ui::app::ShellApp;
use caelestia_ui::drawers::DrawerId;
use caelestia_ui::state::{PanelKind, ShellMsg, ShellState};
use caelestia_ui::surfaces::dashboard::{DashboardTab, enabled_tabs};
use caelestia_wayland::{
    BridgeCommand, KeyboardInteractivity, Layer, PointerEventSnapshot, ShellProgram,
};

#[test]
fn dashboard_lifecycle_via_shell_state_and_drawer_registry() {
    let mut cfg = ConfigRoot::default();
    cfg.appearance.anim.enabled = false;
    let mut state = ShellState::new(cfg, Scheme::fallback_dark());

    assert!(state.open_panels.contains(&PanelKind::Drawers));
    assert!(!state.open_panels.contains(&PanelKind::Dashboard));
    assert!(!state.drawer_registry.wants_keyboard("default"));
    assert_eq!(
        state.drawer_registry.keyboard_interactivity("default"),
        KeyboardInteractivity::None
    );
    assert!(state.drawer_blur_rects(1920.0, 1080.0).is_empty());
    assert_eq!(state.dashboard_blob_uniforms(1920.0, 1080.0).rect_count, 0);

    // IPC "dashboard toggle" opens Dashboard -> updates Drawers input mask, blur, layer, keyboard
    let (resp, msg) = state.handle_ipc_query(&IpcRequest::Call {
        target: "dashboard".into(),
        method: "toggle".into(),
        args: Vec::new(),
    });
    assert!(resp.ok);
    let mut cmds = match msg {
        Some(m) => state.update(m),
        None => panic!("expected IPC ShellMsg"),
    };
    let base_t = Instant::now();
    for step in 1..=120 {
        cmds.extend(state.tick_animations(base_t + Duration::from_millis(step * 16)));
        if !state.motion.has_active() {
            break;
        }
    }
    let drawers_id = PanelKind::Drawers.surface_id();
    assert!(cmds.iter().any(|c| matches!(
        c,
        BridgeCommand::UpdateInputRegion { id, regions: None } if *id == drawers_id
    )));
    assert!(cmds.iter().any(|c| matches!(
        c,
        BridgeCommand::UpdateBlur { id, visible: true, regions } if *id == drawers_id && !regions.is_empty()
    )));
    assert!(cmds.iter().any(|c| matches!(
        c,
        BridgeCommand::UpdateKeyboardInteractivity {
            id,
            interactivity: KeyboardInteractivity::OnDemand
        } if *id == drawers_id
    )));
    assert!(state.open_panels.contains(&PanelKind::Dashboard));
    assert!(
        state
            .drawer_registry
            .is_shortcut_active("default", DrawerId::Dashboard)
    );
    assert_eq!(state.drawer_blur_rects(1920.0, 1080.0).len(), 1);
    assert_eq!(state.dashboard_blob_uniforms(1920.0, 1080.0).rect_count, 1);

    // Fullscreen suppresses Dashboard in DrawerRegistry and sets InputRegion empty
    let mut fs_cmds = state.update(ShellMsg::FullscreenChanged {
        screen: "default".into(),
        actual_fullscreen: true,
    });
    for step in 121..=240 {
        fs_cmds.extend(state.tick_animations(base_t + Duration::from_millis(step * 16)));
        if !state.motion.has_active() {
            break;
        }
    }
    assert_eq!(
        state
            .drawer_registry
            .state("default", DrawerId::Dashboard)
            .map(|s| s.open),
        Some(false)
    );
    assert!(fs_cmds.iter().any(|c| matches!(
        c,
        BridgeCommand::UpdateInputRegion { id, regions: Some(r) } if *id == drawers_id && r.is_empty()
    )));

    // Exit fullscreen restores idle input regions
    let unfs_cmds = state.update(ShellMsg::FullscreenChanged {
        screen: "default".into(),
        actual_fullscreen: false,
    });
    assert!(unfs_cmds.iter().any(|c| matches!(
        c,
        BridgeCommand::UpdateInputRegion { id, regions: Some(r) } if *id == drawers_id && !r.is_empty()
    )));

    // Opening and closing Dashboard via ShellMsg emits Drawers updates cleanly
    let _ = state.update(ShellMsg::OpenPanel(PanelKind::Dashboard));
    let close_cmds = state.update(ShellMsg::ClosePanel(PanelKind::Dashboard));
    assert!(close_cmds.iter().any(|c| matches!(
        c,
        BridgeCommand::UpdateInputRegion { id, regions: Some(r) } if *id == drawers_id && !r.is_empty()
    )));
    assert!(close_cmds.iter().any(|c| matches!(
        c,
        BridgeCommand::UpdateKeyboardInteractivity {
            id,
            interactivity: KeyboardInteractivity::None
        } if *id == drawers_id
    )));
    assert!(state.drawer_blur_rects(1920.0, 1080.0).is_empty());
    assert_eq!(state.dashboard_blob_uniforms(1920.0, 1080.0).rect_count, 0);
}

#[test]
fn dashboard_hover_width_drag_shortcut_and_dismiss_match_config() {
    let mut cfg = ConfigRoot::default();
    cfg.dashboard.show_on_hover = true;
    cfg.dashboard.hover_thickness = 12;
    cfg.dashboard.hover_width = 50;
    cfg.dashboard.drag_threshold = 50;
    cfg.bar.position = "bottom".into();

    let mut app = ShellApp::new(ShellState::new(cfg, Scheme::fallback_dark()));
    let drawers_id = PanelKind::Drawers.surface_id();
    let _ = app.on_output_changed("default", 1600, 900, 1);

    // Centered 50% strip around x=800: hovering far left (x=120, y=4) must NOT open
    let miss_cmds = app.on_pointer_event(
        drawers_id,
        &PointerEventSnapshot::Motion { pos: (120.0, 4.0) },
    );
    assert!(miss_cmds.is_empty());
    assert!(!app.state.open_panels.contains(&PanelKind::Dashboard));

    // Hovering centered top strip (x=800, y=4) opens Dashboard
    let hover_open = app.on_pointer_event(
        drawers_id,
        &PointerEventSnapshot::Motion { pos: (800.0, 4.0) },
    );
    assert!(app.state.open_panels.contains(&PanelKind::Dashboard));
    assert!(!hover_open.is_empty());

    // Moving outside while show_on_hover=true and !shortcut_active closes Dashboard
    let _ = app.on_pointer_event(
        drawers_id,
        &PointerEventSnapshot::Motion {
            pos: (800.0, 750.0),
        },
    );
    assert!(!app.state.open_panels.contains(&PanelKind::Dashboard));

    // Programmatic/IPC open keeps shortcut_active so cursor motion outside does not close it
    let _ = app.update(ShellMsg::OpenPanel(PanelKind::Dashboard));
    assert!(
        app.state
            .drawer_registry
            .is_shortcut_active("default", DrawerId::Dashboard)
    );
    let redundant_motion = app.on_pointer_event(
        drawers_id,
        &PointerEventSnapshot::Motion {
            pos: (100.0, 800.0),
        },
    );
    assert!(redundant_motion.is_empty());
    assert!(app.state.open_panels.contains(&PanelKind::Dashboard));

    // Click outside dismisses transient Dashboard
    let _ = app.on_pointer_event(
        drawers_id,
        &PointerEventSnapshot::Press {
            pos: (50.0, 850.0),
            button: 1,
        },
    );
    let _ = app.on_pointer_event(
        drawers_id,
        &PointerEventSnapshot::Release {
            pos: (50.0, 850.0),
            button: 1,
        },
    );
    assert!(!app.state.open_panels.contains(&PanelKind::Dashboard));

    // With show_on_hover=false, hover does nothing, drag > drag_threshold opens, drag up closes
    let mut drag_cfg = app.state.config.clone();
    drag_cfg.dashboard.show_on_hover = false;
    let _ = app.update(ShellMsg::ConfigReloaded(Box::new(drag_cfg)));

    let _ = app.on_pointer_event(
        drawers_id,
        &PointerEventSnapshot::Motion { pos: (800.0, 4.0) },
    );
    assert!(!app.state.open_panels.contains(&PanelKind::Dashboard));

    let _ = app.on_pointer_event(
        drawers_id,
        &PointerEventSnapshot::Press {
            pos: (800.0, 4.0),
            button: 1,
        },
    );
    // Below threshold (30 <= 50) stays closed
    let _ = app.on_pointer_event(
        drawers_id,
        &PointerEventSnapshot::Motion { pos: (800.0, 34.0) },
    );
    assert!(!app.state.open_panels.contains(&PanelKind::Dashboard));
    // Above threshold (65 > 50) opens Dashboard
    let _ = app.on_pointer_event(
        drawers_id,
        &PointerEventSnapshot::Motion { pos: (800.0, 69.0) },
    );
    assert!(app.state.open_panels.contains(&PanelKind::Dashboard));
    let _ = app.on_pointer_event(
        drawers_id,
        &PointerEventSnapshot::Release {
            pos: (800.0, 69.0),
            button: 1,
        },
    );

    // Drag up > 50px closes Dashboard
    let _ = app.on_pointer_event(
        drawers_id,
        &PointerEventSnapshot::Press {
            pos: (800.0, 120.0),
            button: 1,
        },
    );
    let _ = app.on_pointer_event(
        drawers_id,
        &PointerEventSnapshot::Motion { pos: (800.0, 60.0) },
    );
    assert!(!app.state.open_panels.contains(&PanelKind::Dashboard));
    let _ = app.on_pointer_event(
        drawers_id,
        &PointerEventSnapshot::Release {
            pos: (800.0, 60.0),
            button: 1,
        },
    );
}

#[test]
fn dashboard_config_disables_tabs_and_honors_global_values() {
    let mut cfg = ConfigRoot::default();
    cfg.dashboard.show_media = false;
    cfg.dashboard.show_notes = false;
    cfg.dashboard.show_terminal = true;
    cfg.dashboard.show_clock_seconds = true;
    cfg.services.use_twelve_hour_clock = true;
    cfg.border.thickness = 0; // clamped to 2

    let tabs = enabled_tabs(&cfg.dashboard);
    assert_eq!(tabs.len(), 4);
    assert!(!tabs.iter().any(|(t, _)| *t == DashboardTab::Media));
    assert!(!tabs.iter().any(|(t, _)| *t == DashboardTab::Notes));
    assert!(tabs.iter().any(|(t, _)| *t == DashboardTab::Terminal));

    let mut app = ShellApp::new(ShellState::new(cfg, Scheme::fallback_dark()));
    let ctx = app.state.screen_ctx_for("default");
    assert!((ctx.min_border_thickness - 2.0).abs() < f32::EPSILON);
    assert!((ctx.clamped_border_thickness - 2.0).abs() < f32::EPSILON);

    let _ = app.update(ShellMsg::OpenPanel(PanelKind::Dashboard));
    {
        let _view = app.view(PanelKind::Drawers.surface_id());
    }
    assert_eq!(
        app.state.drawer_registry.target_layer("default", &ctx),
        Layer::Top
    );

    // Disabling dashboard in config closes it and blocks reopen
    let mut disabled_cfg = app.state.config.clone();
    disabled_cfg.dashboard.enabled = false;
    let _ = app.update(ShellMsg::ConfigReloaded(Box::new(disabled_cfg)));
    assert!(!app.state.open_panels.contains(&PanelKind::Dashboard));
    let _ = app.update(ShellMsg::OpenPanel(PanelKind::Dashboard));
    assert!(!app.state.open_panels.contains(&PanelKind::Dashboard));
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
            [BridgeCommand::RequestRedraw(id)] if *id == PanelKind::Drawers.surface_id()
        ));
        assert_eq!(app.state.dashboard.active_tab, expected);
        let _view = app.view(PanelKind::Drawers.surface_id());
    }
}
