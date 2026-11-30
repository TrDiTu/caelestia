//! Top-to-bottom end-to-end verification of the flattened `crates/caelestia-ui/src/drawers/`
//! architecture (`mod.rs`, `exclusions.rs`, `visibility.rs`, `layout.rs`, `regions.rs`,
//! `interactions.rs`, `blob.rs`).

use caelestia_config::schema::ConfigRoot;
use caelestia_ui::drawers::{
    BlobInvertedRectSpec, DrawerDescriptor, DrawerEdge, DrawerId, DrawerOwnership, DrawerRegistry,
    InputMaskMode, PanelRegion, RegistryScreenContext,
};
use caelestia_ui::surfaces::dashboard::drawer_descriptor as dashboard_descriptor;
use caelestia_wayland::{KeyboardInteractivity, Layer};
use iced_core::Color;

#[allow(clippy::too_many_arguments)]
fn desc(
    id: DrawerId,
    edge: DrawerEdge,
    ownership: DrawerOwnership,
    wants_keyboard: bool,
    suppress_on_fullscreen: bool,
    is_transient_overlay: bool,
    pinnable: bool,
    counts_for_notif_room: bool,
    in_side_column: bool,
    participates_in_blob_group: bool,
    reserve_when_open: bool,
    exclusive_zone: i32,
    hover_thickness: f32,
    show_on_hover: bool,
    drag_threshold: f32,
) -> DrawerDescriptor {
    DrawerDescriptor {
        id,
        edge,
        ownership,
        enabled: true,
        wants_keyboard,
        suppress_on_fullscreen,
        is_transient_overlay,
        pinnable,
        counts_for_notif_room,
        in_side_column,
        participates_in_blob_group,
        reserve_when_open,
        exclusive_zone,
        hover_thickness,
        show_on_hover,
        drag_threshold,
        radius: 18.0,
        deform_scale: 0.1,
    }
}

fn ctx() -> RegistryScreenContext {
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
        overview_hover_thickness: 10.0,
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
fn top_to_bottom_flattened_drawers_lifecycle() {
    let cfg = ConfigRoot::default();
    let mut c = ctx();

    // Boot and single-descriptor registration (Bar, Dock, Dashboard, plus 6 drawers)
    let mut reg = DrawerRegistry::new();
    reg.register(desc(
        DrawerId::Bar,
        DrawerEdge::Top,
        DrawerOwnership::PerScreen,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        true,
        40,
        0.0,
        false,
        0.0,
    ));
    reg.register(desc(
        DrawerId::Dock,
        DrawerEdge::Bottom,
        DrawerOwnership::PerScreen,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        true,
        56,
        0.0,
        false,
        0.0,
    ));
    reg.register(dashboard_descriptor(&cfg));
    reg.register(desc(
        DrawerId::Launcher,
        DrawerEdge::Bottom,
        DrawerOwnership::SingleGlobal,
        true,
        true,
        true,
        false,
        false,
        false,
        true,
        false,
        0,
        6.0,
        true,
        24.0,
    ));
    reg.register(desc(
        DrawerId::Sidebar,
        DrawerEdge::Right,
        DrawerOwnership::PerScreen,
        true,
        false,
        false,
        true,
        false,
        true,
        true,
        true,
        360,
        0.0,
        false,
        24.0,
    ));
    reg.register(desc(
        DrawerId::Osd,
        DrawerEdge::Right,
        DrawerOwnership::PerScreen,
        false,
        false,
        false,
        false,
        true,
        false,
        true,
        false,
        0,
        4.0,
        false,
        0.0,
    ));
    reg.register(desc(
        DrawerId::Notifications,
        DrawerEdge::Floating,
        DrawerOwnership::PerScreen,
        false,
        false,
        false,
        false,
        false,
        false,
        true,
        false,
        0,
        0.0,
        false,
        0.0,
    ));
    reg.register(desc(
        DrawerId::Utilities,
        DrawerEdge::Bottom,
        DrawerOwnership::PerScreen,
        true,
        false,
        false,
        false,
        true,
        true,
        true,
        false,
        0,
        4.0,
        true,
        0.0,
    ));
    reg.register(desc(
        DrawerId::Popouts,
        DrawerEdge::Floating,
        DrawerOwnership::PerScreen,
        true,
        true,
        false,
        false,
        false,
        false,
        true,
        false,
        0,
        0.0,
        false,
        0.0,
    ));

    reg.ensure_screen("DP-1");
    reg.ensure_screen("HDMI-A-1");
    reg.set_open("DP-1", DrawerId::Bar, true);
    reg.set_open("DP-1", DrawerId::Dock, true);
    assert_eq!(reg.descriptors().len(), 9);

    // Descriptor-driven exclusions (`exclusions.rs`)
    let ex0 = reg.solve_exclusions("DP-1", &c);
    assert_eq!(ex0.top_exclusion, 40);
    assert_eq!(ex0.bottom_exclusion, 56);
    assert_eq!(ex0.left_exclusion, 8);
    assert_eq!(ex0.right_exclusion, 8);
    assert_eq!(ex0.usable_area.width, 1920 - 16);
    assert_eq!(ex0.usable_area.height, 1080 - 40 - 56);

    // Pin + open Sidebar (360px right): usable_area shrinks cleanly
    if let Some(st) = reg.state_mut("DP-1", DrawerId::Sidebar) {
        st.pinned = true;
        st.region = PanelRegion {
            x: 1552.0,
            y: 0.0,
            width: 360.0,
            height: 980.0,
            offset_scale: 0.0,
            visible: true,
            radius: 18.0,
            ..Default::default()
        };
    }
    reg.set_open("DP-1", DrawerId::Sidebar, true);
    let ex1 = reg.solve_exclusions("DP-1", &c);
    assert_eq!(ex1.right_exclusion, 360);
    assert_eq!(ex1.usable_area.width, 1920 - 8 - 360);

    // Close Sidebar before checking idle input regions
    if let Some(st) = reg.state_mut("DP-1", DrawerId::Sidebar) {
        st.open = false;
        st.region.offset_scale = 1.0;
        st.region.visible = false;
    }

    // Closed regions and hover/drag triggers (`regions.rs`, `interactions.rs`)
    if let Some(st) = reg.state_mut("DP-1", DrawerId::Dashboard) {
        st.region = PanelRegion {
            x: 400.0,
            y: 0.0,
            width: 920.0,
            height: 490.0,
            offset_scale: 1.0,
            visible: false,
            radius: 24.0,
            deform_scale: 0.1,
            ..Default::default()
        };
    }
    if let Some(st) = reg.state_mut("DP-1", DrawerId::Launcher) {
        st.region = PanelRegion {
            x: 600.0,
            y: 620.0,
            width: 640.0,
            height: 400.0,
            offset_scale: 1.0,
            visible: false,
            radius: 20.0,
            deform_scale: 0.1,
            ..Default::default()
        };
    }

    assert_eq!(
        reg.keyboard_interactivity("DP-1"),
        KeyboardInteractivity::None
    );
    let mask_idle = reg.solve_input_mask("DP-1", &c);
    assert!(matches!(mask_idle, InputMaskMode::Regions(ref r) if r.len() >= 6));
    assert_eq!(
        reg.evaluate_hover("DP-1", &c, (650.0, 2.0)),
        Some(DrawerId::Dashboard)
    );
    assert_eq!(
        reg.evaluate_drag("DP-1", &c, (650.0, 10.0), (650.0, 50.0)),
        Some((DrawerId::Dashboard, true))
    );
    assert_eq!(
        reg.evaluate_drag("DP-1", &c, (650.0, 1070.0), (650.0, 1020.0)),
        Some((DrawerId::Launcher, true))
    );

    // Global ownership and single-transient exclusivity (`visibility.rs`)
    reg.set_open("DP-1", DrawerId::Launcher, true);
    if let Some(st) = reg.state_mut("DP-1", DrawerId::Launcher) {
        st.region.offset_scale = 0.0;
        st.region.visible = true;
    }
    assert!(reg.foreign_global_open("HDMI-A-1", DrawerId::Launcher));
    assert_eq!(reg.solve_input_mask("DP-1", &c), InputMaskMode::FullScreen);

    // Opening Dashboard auto-closes Launcher (`57dfdd03`)
    reg.set_open("DP-1", DrawerId::Dashboard, true);
    if let Some(st) = reg.state_mut("DP-1", DrawerId::Dashboard) {
        st.region.offset_scale = 0.0;
        st.region.visible = true;
    }
    if let Some(st) = reg.state_mut("DP-1", DrawerId::Launcher) {
        st.region.offset_scale = 1.0;
        st.region.visible = false;
    }
    assert_eq!(
        reg.state("DP-1", DrawerId::Launcher).map(|s| s.open),
        Some(false)
    );
    assert!(!reg.foreign_global_open("HDMI-A-1", DrawerId::Launcher));

    // Re-open Launcher on HDMI-A-1, then unload HDMI-A-1 to verify global cleanup
    reg.set_open("HDMI-A-1", DrawerId::Launcher, true);
    assert!(reg.foreign_global_open("DP-1", DrawerId::Launcher));
    reg.unload_screen("HDMI-A-1");
    assert!(!reg.foreign_global_open("DP-1", DrawerId::Launcher));

    // Cross-panel room, keyboard focus, and popout overlap (`layout.rs`)
    if let Some(st) = reg.state_mut("DP-1", DrawerId::Osd) {
        st.open = true;
        st.region = PanelRegion {
            x: 1580.0,
            y: 20.0,
            width: 300.0,
            height: 180.0,
            offset_scale: 0.0,
            visible: true,
            radius: 16.0,
            ..Default::default()
        };
    }
    if let Some(st) = reg.state_mut("DP-1", DrawerId::Utilities) {
        st.open = true;
        st.region = PanelRegion {
            x: 1500.0,
            y: 210.0,
            width: 380.0,
            height: 140.0,
            offset_scale: 0.0,
            visible: true,
            radius: 16.0,
            ..Default::default()
        };
    }
    if let Some(st) = reg.state_mut("DP-1", DrawerId::Popouts) {
        st.open = true;
        st.region = PanelRegion {
            x: 1440.0,
            y: 0.0,
            width: 320.0,
            height: 220.0,
            non_anim_width: 320.0,
            non_anim_height: 220.0,
            offset_scale: 0.0,
            visible: true,
            radius: 16.0,
            ..Default::default()
        };
    }
    if let Some(st) = reg.state_mut("DP-1", DrawerId::Notifications) {
        st.open = true;
        st.region = PanelRegion {
            x: 1460.0,
            y: 20.0,
            width: 400.0,
            height: 160.0,
            offset_scale: 0.0,
            visible: true,
            radius: 16.0,
            ..Default::default()
        };
    }

    // `Utilities` lowest edge = 210 + 140 = 350; remaining height = 1080 - 40 - 8 - 350 = 682
    assert!((reg.notif_room("DP-1", &c) - 682.0).abs() < 0.01);
    assert!((reg.side_column_width("DP-1") - 380.0).abs() < 0.01);
    assert!(reg.popout_covers_notifications("DP-1"));
    assert_eq!(
        reg.keyboard_interactivity("DP-1"),
        KeyboardInteractivity::OnDemand
    );
    assert_eq!(reg.target_layer("DP-1", &c), Layer::Top);

    // BlobGroup uniforms and blur rects (`blob.rs`, `regions.rs`)
    let blurs = reg.solve_blur_rects("DP-1", &c);
    // Open blob drawers: Dashboard, Osd, Notifications, Utilities, Popouts (5)
    assert_eq!(blurs.len(), 5);
    let uniforms = reg.to_blob_uniforms(
        "DP-1",
        &c,
        Color::from_rgb(0.1, 0.1, 0.12),
        32.0,
        BlobInvertedRectSpec {
            enabled: true,
            border_left: 8.0,
            border_right: 8.0,
            border_top: 40.0,
            border_bottom: 8.0,
            border_rounding: 16.0,
            ..Default::default()
        },
    );
    // Bar & Dock have participates_in_blob_group = false, so only the 5 open panels pack
    assert_eq!(uniforms.rect_count, 5);

    // Fullscreen suppression and pinned Sidebar suspend/restore
    // Close non-suppressed Utilities/Osd/Notifications so only Dashboard + Popouts + pinned Sidebar exist
    for id in [DrawerId::Utilities, DrawerId::Osd, DrawerId::Notifications] {
        if let Some(st) = reg.state_mut("DP-1", id) {
            st.open = false;
            st.region.offset_scale = 1.0;
            st.region.visible = false;
        }
    }
    if let Some(st) = reg.state_mut("DP-1", DrawerId::Sidebar) {
        st.open = true;
        st.region.offset_scale = 0.0;
        st.region.visible = true;
    }

    c.has_fullscreen = true;
    c.actual_fullscreen = true;
    reg.set_fullscreen("DP-1", true);
    for id in [DrawerId::Dashboard, DrawerId::Popouts, DrawerId::Sidebar] {
        if let Some(st) = reg.state_mut("DP-1", id)
            && !st.open
        {
            st.region.offset_scale = 1.0;
            st.region.visible = false;
        }
    }
    assert_eq!(
        reg.state("DP-1", DrawerId::Dashboard).map(|s| s.open),
        Some(false)
    );
    assert_eq!(
        reg.state("DP-1", DrawerId::Popouts).map(|s| s.open),
        Some(false)
    );
    assert_eq!(
        reg.state("DP-1", DrawerId::Sidebar)
            .map(|s| (s.open, s.suspended)),
        Some((false, true))
    );
    // Pinned suspended Sidebar still reserves 360px exclusion!
    assert_eq!(reg.solve_exclusions("DP-1", &c).right_exclusion, 360);
    assert_eq!(reg.solve_input_mask("DP-1", &c), InputMaskMode::Empty);
    assert!(reg.solve_blur_rects("DP-1", &c).is_empty());
    assert_eq!(
        reg.to_blob_uniforms(
            "DP-1",
            &c,
            Color::BLACK,
            32.0,
            BlobInvertedRectSpec::default()
        )
        .rect_count,
        0
    );

    // Un-fullscreen restores pinned Sidebar & enables sidebar_passthrough
    c.has_fullscreen = false;
    c.actual_fullscreen = false;
    reg.set_fullscreen("DP-1", false);
    assert_eq!(
        reg.state("DP-1", DrawerId::Sidebar).map(|s| s.open),
        Some(true)
    );
    assert!(reg.sidebar_passthrough("DP-1", 0));
}
