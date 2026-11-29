//! Integration tests for `caelestia_ui::drawers` (`DrawerRegistry` + `ExclusionsState`).

use caelestia_ui::drawers::{
    BlobInvertedRectSpec, DrawerDescriptor, DrawerEdge, DrawerId, DrawerOwnership, DrawerRegistry,
    ExclusionsInput, ExclusionsState, InputMaskMode, PanelRegion, RegistryScreenContext,
};
use caelestia_ui::shaders::MAX_BLOB_RECTS;
use caelestia_wayland::{KeyboardInteractivity, Layer};
use iced_core::Color;

fn default_ctx() -> RegistryScreenContext {
    RegistryScreenContext {
        win_width: 1920.0,
        win_height: 1080.0,
        left_margin: 8.0,
        right_margin: 8.0,
        top_margin: 40.0,
        bottom_margin: 8.0,
        border_thickness: 8.0,
        clamped_border_thickness: 8.0,
        bar_position: "top".into(),
        bar_clamped_thickness: 40.0,
        bar_island_margin: 0.0,
        bar_is_island: false,
        drag_mask_padding: 0.0,
        overview_hover_top_left: true,
        overview_hover_thickness: 8.0,
        focus_grab_active: false,
        open_dialogs: 0,
        has_fullscreen: false,
        actual_fullscreen: false,
        show_over_fullscreen: false,
        osd_active: false,
        context_popout_open: false,
    }
}

#[test]
fn exclusions_and_registry_pipeline_work_end_to_end() {
    let mut reg = DrawerRegistry::new();
    reg.register(DrawerDescriptor {
        id: DrawerId::Dashboard,
        edge: DrawerEdge::Top,
        ownership: DrawerOwnership::PerScreen,
        enabled: true,
        wants_keyboard: true,
        suppress_on_fullscreen: true,
        is_transient_overlay: true,
        pinnable: false,
        counts_for_notif_room: false,
        in_side_column: false,
        participates_in_blob_group: true,
        hover_thickness: 4.0,
        show_on_hover: true,
        drag_threshold: 24.0,
        radius: 24.0,
        deform_scale: 0.1,
    });
    reg.register(DrawerDescriptor {
        id: DrawerId::Launcher,
        edge: DrawerEdge::Bottom,
        ownership: DrawerOwnership::SingleGlobal,
        enabled: true,
        wants_keyboard: true,
        suppress_on_fullscreen: true,
        is_transient_overlay: true,
        pinnable: false,
        counts_for_notif_room: false,
        in_side_column: false,
        participates_in_blob_group: true,
        hover_thickness: 4.0,
        show_on_hover: true,
        drag_threshold: 24.0,
        radius: 20.0,
        deform_scale: 0.1,
    });
    reg.register(DrawerDescriptor {
        id: DrawerId::Sidebar,
        edge: DrawerEdge::Right,
        ownership: DrawerOwnership::PerScreen,
        enabled: true,
        wants_keyboard: true,
        suppress_on_fullscreen: false,
        is_transient_overlay: false,
        pinnable: true,
        counts_for_notif_room: false,
        in_side_column: true,
        participates_in_blob_group: true,
        hover_thickness: 0.0,
        show_on_hover: false,
        drag_threshold: 24.0,
        radius: 20.0,
        deform_scale: 0.1,
    });

    reg.ensure_screen("DP-1");
    reg.ensure_screen("HDMI-A-1");
    if let Some(st) = reg.state_mut("DP-1", DrawerId::Sidebar) {
        st.pinned = true;
        st.open = true;
        st.region = PanelRegion {
            x: 1552.0,
            y: 0.0,
            width: 360.0,
            height: 1032.0,
            offset_scale: 0.0,
            visible: true,
            radius: 20.0,
            ..Default::default()
        };
    }

    let ex = ExclusionsState::compute(&ExclusionsInput {
        screen_width: 1920,
        screen_height: 1080,
        bar_position: "top",
        bar_exclusive_zone: 40,
        bar_is_island: false,
        dock_enabled: false,
        dock_position: "bottom",
        dock_exclusive_zone: 0,
        dock_content_thickness: 0,
        dock_island_margin: 0,
        dock_reserve_space: false,
        dock_dodge_enabled: false,
        dock_persistent: false,
        border_thickness: 8,
        sidebar_enabled: true,
        sidebar_pinned: true,
        sidebar_open: true,
        sidebar_suspended: false,
        sidebar_width: 360,
        dock_open: false,
    });
    assert_eq!(ex.usable_area.width, 1920 - 8 - 368);

    let ctx = default_ctx();
    assert!(reg.sidebar_passthrough("DP-1", 0));
    assert_eq!(
        reg.keyboard_interactivity("DP-1"),
        KeyboardInteractivity::OnDemand
    );
    assert_eq!(reg.target_layer("DP-1", &ctx), Layer::Top);

    reg.set_open("DP-1", DrawerId::Launcher, true);
    assert!(reg.foreign_global_open("HDMI-A-1", DrawerId::Launcher));
    assert_eq!(
        reg.solve_input_mask("DP-1", &ctx),
        InputMaskMode::FullScreen
    );

    let mut fs_ctx = ctx.clone();
    fs_ctx.has_fullscreen = true;
    reg.set_fullscreen("DP-1", true);
    assert_eq!(reg.solve_input_mask("DP-1", &fs_ctx), InputMaskMode::Empty);
    reg.set_fullscreen("DP-1", false);
    assert_eq!(
        reg.state("DP-1", DrawerId::Sidebar).map(|s| s.open),
        Some(true)
    );

    assert_eq!(
        reg.evaluate_drag("DP-1", &ctx, (500.0, 10.0), (500.0, 50.0)),
        Some((DrawerId::Dashboard, true))
    );
    let uniforms = reg.to_blob_uniforms(
        "DP-1",
        &ctx,
        Color::BLACK,
        32.0,
        BlobInvertedRectSpec::default(),
    );
    assert_eq!(uniforms.rect_count, 1);
    assert!(uniforms.rect_count as usize <= MAX_BLOB_RECTS);
}
