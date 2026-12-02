//! Headless integration tests for Material 3 drawer animation lifecycle and zero-idle settling.

use std::time::{Duration, Instant};

use caelestia_config::schema::ConfigRoot;
use caelestia_config::theme::Scheme;
use caelestia_ui::drawers::{DrawerId, DrawerRuntimeState};
use caelestia_ui::state::{PanelKind, ShellMsg, ShellState};
use caelestia_wayland::BridgeCommand;

fn dash_state(state: &ShellState) -> DrawerRuntimeState {
    match state.drawer_registry.state("default", DrawerId::Dashboard) {
        Some(st) => *st,
        None => panic!("dashboard drawer should be registered on default screen"),
    }
}

#[test]
fn dashboard_open_close_animates_overshoots_and_settles_to_idle() {
    let mut cfg = ConfigRoot::default();
    cfg.appearance.anim.enabled = true;
    cfg.dashboard.enabled = true;

    let mut state = ShellState::new(cfg, Scheme::fallback_dark());
    let base_t = Instant::now();

    // Closed at rest.
    let initial_st = dash_state(&state);
    assert!(!initial_st.region.visible);
    assert!((initial_st.region.offset_scale - 1.0).abs() < 1e-4);
    assert!(!state.motion.has_active());

    // Open -> activates animation, stays < 1.0 once ticked.
    let open_cmds = state.update(ShellMsg::OpenPanel(PanelKind::Dashboard));
    assert!(
        open_cmds
            .iter()
            .any(|c| matches!(c, BridgeCommand::SetAnimationActive { active: true, .. }))
    );
    assert!(state.motion.has_active());

    let mut min_offset = 1.0f32;
    let mut saw_non_identity_deform = false;
    let mut all_cmds = Vec::new();
    for step in 1..=180 {
        let now = base_t + Duration::from_millis(step * 16);
        all_cmds.extend(state.tick_animations(now));
        let st = dash_state(&state);
        min_offset = min_offset.min(st.region.offset_scale);
        if (st.inv_deform[3] - 1.0).abs() > 1e-3 {
            saw_non_identity_deform = true;
        }
        if !state.motion.has_active() {
            break;
        }
    }
    assert!(
        min_offset < 0.0,
        "expected DefaultSpatial overshoot < 0.0, got {min_offset}"
    );
    assert!(
        saw_non_identity_deform,
        "expected velocity-driven invDeform while sliding"
    );
    assert!(!state.motion.has_active());
    assert!(
        all_cmds
            .iter()
            .any(|c| matches!(c, BridgeCommand::SetAnimationActive { active: false, .. }))
    );

    let open_st = dash_state(&state);
    assert!(open_st.region.visible);
    assert!((open_st.region.offset_scale - 0.0).abs() < 1e-4);
    assert_eq!(open_st.inv_deform, [1.0, 0.0, 0.0, 1.0]);

    // Close -> stays visible while animating out, hides only upon settle.
    let _ = state.update(ShellMsg::ClosePanel(PanelKind::Dashboard));
    let _ = state.tick_animations(base_t + Duration::from_millis(200 * 16));
    let mid_close = dash_state(&state);
    assert!(mid_close.region.visible);

    for step in 201..=360 {
        let now = base_t + Duration::from_millis(step * 16);
        let _ = state.tick_animations(now);
        if !state.motion.has_active() {
            break;
        }
    }
    let closed_st = dash_state(&state);
    assert!(!closed_st.region.visible);
    assert!((closed_st.region.offset_scale - 1.0).abs() < 1e-4);
    assert!(!state.motion.has_active());
}

#[test]
fn disabled_animations_snap_immediately_without_ticks() {
    let mut cfg = ConfigRoot::default();
    cfg.appearance.anim.enabled = false;
    cfg.dashboard.enabled = true;

    let mut state = ShellState::new(cfg, Scheme::fallback_dark());
    let cmds = state.update(ShellMsg::OpenPanel(PanelKind::Dashboard));
    assert!(!state.motion.has_active());
    assert!(
        !cmds
            .iter()
            .any(|c| matches!(c, BridgeCommand::SetAnimationActive { active: true, .. }))
    );
    let st = dash_state(&state);
    assert!(st.region.visible);
    assert_eq!(st.region.offset_scale, 0.0);
}
