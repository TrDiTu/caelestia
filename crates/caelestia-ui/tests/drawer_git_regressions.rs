//! Universal cross-subsystem invariant matrix tests & historical `dev` git-log
//! regression guards for `DrawerRegistry` and `ExclusionsState`.

use caelestia_ui::drawers::{
    BlobInvertedRectSpec, DrawerDescriptor, DrawerEdge, DrawerId, DrawerOwnership, DrawerRegistry,
    InputMaskMode, PanelRegion, RegistryScreenContext,
};
use caelestia_wayland::{InputRect, KeyboardInteractivity};
use iced_core::Color;

fn make_ctx(bar_is_island: bool) -> RegistryScreenContext {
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
        bar_island_margin: if bar_is_island { 8.0 } else { 0.0 },
        bar_is_island,
        drag_mask_padding: 0.0,
        overview_hover_top_left: false,
        overview_hover_thickness: 0.0,
        focus_grab_active: false,
        open_dialogs: 0,
        has_fullscreen: false,
        actual_fullscreen: false,
        show_over_fullscreen: false,
        osd_active: false,
        context_popout_open: false,
        ..Default::default()
    }
}

fn rect_contains(r: &InputRect, x: f32, y: f32) -> bool {
    let xi = x.round() as i32;
    let yi = y.round() as i32;
    xi >= r.x && xi <= r.x + r.width && yi >= r.y && yi <= r.y + r.height
}

fn edge_hover_point(edge: DrawerEdge, ctx: &RegistryScreenContext, ext: f32) -> (f32, f32) {
    let mid_d = (ext * 0.5).max(1.0);
    match edge {
        DrawerEdge::Top => (500.0, mid_d),
        DrawerEdge::Bottom => (500.0, ctx.win_height - mid_d),
        DrawerEdge::Left => (mid_d, 300.0),
        DrawerEdge::Right => (ctx.win_width - mid_d, 300.0),
        DrawerEdge::Floating => (500.0, 300.0),
    }
}

fn edge_drag_points(edge: DrawerEdge, ctx: &RegistryScreenContext) -> ((f32, f32), (f32, f32)) {
    match edge {
        DrawerEdge::Top => ((500.0, 10.0), (500.0, 50.0)),
        DrawerEdge::Bottom => (
            (500.0, ctx.win_height - 10.0),
            (500.0, ctx.win_height - 50.0),
        ),
        DrawerEdge::Left => ((10.0, 300.0), (50.0, 300.0)),
        DrawerEdge::Right => ((ctx.win_width - 10.0, 300.0), (ctx.win_width - 50.0, 300.0)),
        DrawerEdge::Floating => ((500.0, 300.0), (500.0, 300.0)),
    }
}

fn edge_region(edge: DrawerEdge, ctx: &RegistryScreenContext) -> PanelRegion {
    match edge {
        DrawerEdge::Top => PanelRegion {
            x: 300.0,
            y: 0.0,
            width: 400.0,
            height: 200.0,
            offset_scale: 1.0,
            visible: false,
            radius: 16.0,
            ..Default::default()
        },
        DrawerEdge::Bottom => PanelRegion {
            x: 300.0,
            y: ctx.win_height - 200.0,
            width: 400.0,
            height: 200.0,
            offset_scale: 1.0,
            visible: false,
            radius: 16.0,
            ..Default::default()
        },
        DrawerEdge::Left => PanelRegion {
            x: 0.0,
            y: 100.0,
            width: 300.0,
            height: 400.0,
            offset_scale: 1.0,
            visible: false,
            radius: 16.0,
            ..Default::default()
        },
        DrawerEdge::Right => PanelRegion {
            x: ctx.win_width - 300.0,
            y: 100.0,
            width: 300.0,
            height: 400.0,
            offset_scale: 1.0,
            visible: false,
            radius: 16.0,
            ..Default::default()
        },
        DrawerEdge::Floating => PanelRegion {
            x: 300.0,
            y: 200.0,
            width: 300.0,
            height: 200.0,
            offset_scale: 1.0,
            visible: false,
            radius: 16.0,
            ..Default::default()
        },
    }
}

/// Matrix Invariant 1 (`e30a5167`): Any drawer with `enabled == false` is 100% inert across
/// `set_open`, `evaluate_hover`, `evaluate_drag`, `solve_blur_rects`, `wants_keyboard`, and `to_blob_uniforms`.
#[test]
fn matrix_disabled_drawer_is_inert_across_all_subsystems() {
    let ctx = make_ctx(false);
    for edge in [
        DrawerEdge::Top,
        DrawerEdge::Bottom,
        DrawerEdge::Left,
        DrawerEdge::Right,
        DrawerEdge::Floating,
    ] {
        for wants_keyboard in [false, true] {
            for show_on_hover in [false, true] {
                let mut reg = DrawerRegistry::new();
                reg.register(DrawerDescriptor {
                    id: DrawerId::Custom("probe"),
                    edge,
                    ownership: DrawerOwnership::PerScreen,
                    enabled: false,
                    wants_keyboard,
                    suppress_on_fullscreen: true,
                    is_transient_overlay: true,
                    pinnable: false,
                    counts_for_notif_room: false,
                    in_side_column: false,
                    participates_in_blob_group: true,
                    reserve_when_open: true,
                    exclusive_zone: 64,
                    hover_thickness: 12.0,
                    hover_width: 100.0,
                    show_on_hover,
                    drag_threshold: 20.0,
                    radius: 16.0,
                    deform_scale: 0.1,
                });
                reg.ensure_screen("DP-1");
                if let Some(st) = reg.state_mut("DP-1", DrawerId::Custom("probe")) {
                    st.region = edge_region(edge, &ctx);
                }
                reg.set_open("DP-1", DrawerId::Custom("probe"), true);
                assert_eq!(
                    reg.state("DP-1", DrawerId::Custom("probe")).map(|s| s.open),
                    Some(false)
                );
                assert!(!reg.wants_keyboard("DP-1"));
                let ex = reg.solve_exclusions("DP-1", &ctx);
                assert_eq!(ex.top_exclusion, 8);
                assert_eq!(ex.bottom_exclusion, 8);
                assert_eq!(ex.left_exclusion, 8);
                assert_eq!(ex.right_exclusion, 8);
                assert!(reg.solve_blur_rects("DP-1", &ctx).is_empty());
                assert_eq!(
                    reg.to_blob_uniforms(
                        "DP-1",
                        &ctx,
                        Color::BLACK,
                        32.0,
                        BlobInvertedRectSpec::default()
                    )
                    .rect_count,
                    0
                );
                let ext = DrawerRegistry::edge_extent(&ctx, 12.0);
                let hp = edge_hover_point(edge, &ctx, ext);
                assert!(reg.evaluate_hover("DP-1", &ctx, hp).is_none());
                let (ds, de) = edge_drag_points(edge, &ctx);
                assert!(reg.evaluate_drag("DP-1", &ctx, ds, de).is_none());
            }
        }
    }
}

/// Matrix Invariant 2 (`5f86c3e3` & `8815961c`): On every edge (normal & island bar),
/// whenever `evaluate_hover` triggers at `(x, y)`, `solve_input_mask` MUST contain `(x, y)`.
#[test]
fn matrix_input_mask_always_contains_every_hover_and_drag_trigger() {
    for bar_is_island in [false, true] {
        let ctx = make_ctx(bar_is_island);
        for edge in [
            DrawerEdge::Top,
            DrawerEdge::Bottom,
            DrawerEdge::Left,
            DrawerEdge::Right,
        ] {
            let mut reg = DrawerRegistry::new();
            reg.register(DrawerDescriptor {
                id: DrawerId::Custom("edge_probe"),
                edge,
                ownership: DrawerOwnership::PerScreen,
                enabled: true,
                wants_keyboard: false,
                suppress_on_fullscreen: true,
                is_transient_overlay: false,
                pinnable: false,
                counts_for_notif_room: false,
                in_side_column: false,
                participates_in_blob_group: true,
                reserve_when_open: false,
                exclusive_zone: 0,
                hover_thickness: 14.0,
                hover_width: 100.0,
                show_on_hover: true,
                drag_threshold: 24.0,
                radius: 16.0,
                deform_scale: 0.1,
            });
            reg.ensure_screen("DP-1");
            if let Some(st) = reg.state_mut("DP-1", DrawerId::Custom("edge_probe")) {
                st.region = edge_region(edge, &ctx);
            }

            let ext = DrawerRegistry::edge_extent(&ctx, 14.0);
            let hp = edge_hover_point(edge, &ctx, ext);
            assert_eq!(
                reg.evaluate_hover("DP-1", &ctx, hp),
                Some(DrawerId::Custom("edge_probe"))
            );

            let mask = reg.solve_input_mask("DP-1", &ctx);
            let InputMaskMode::Regions(rects) = mask else {
                panic!("expected Regions mask when closed");
            };
            assert!(
                rects.iter().any(|r| rect_contains(r, hp.0, hp.1)),
                "InputMask missing hover point {hp:?} for edge {edge:?} (island={bar_is_island})"
            );

            let (ds, de) = edge_drag_points(edge, &ctx);
            assert_eq!(
                reg.evaluate_drag("DP-1", &ctx, ds, de),
                Some((DrawerId::Custom("edge_probe"), true))
            );
        }
    }
}

/// Matrix Invariant 3 (`c13fd151` & `1a598622`): `wants_keyboard` and `suppress_on_fullscreen`
/// behave consistently for every combination of flags.
#[test]
fn matrix_keyboard_and_fullscreen_invariants() {
    let ctx = make_ctx(false);
    for wants_keyboard in [false, true] {
        for suppress in [false, true] {
            for pinnable in [false, true] {
                let mut reg = DrawerRegistry::new();
                reg.register(DrawerDescriptor {
                    id: DrawerId::Custom("modal"),
                    edge: DrawerEdge::Top,
                    ownership: DrawerOwnership::PerScreen,
                    enabled: true,
                    wants_keyboard,
                    suppress_on_fullscreen: suppress,
                    is_transient_overlay: false,
                    pinnable,
                    counts_for_notif_room: false,
                    in_side_column: false,
                    participates_in_blob_group: true,
                    reserve_when_open: false,
                    exclusive_zone: 0,
                    hover_thickness: 4.0,
                    hover_width: 100.0,
                    show_on_hover: false,
                    drag_threshold: 24.0,
                    radius: 16.0,
                    deform_scale: 0.1,
                });
                reg.ensure_screen("DP-1");
                if let Some(st) = reg.state_mut("DP-1", DrawerId::Custom("modal")) {
                    st.pinned = pinnable;
                    st.region = edge_region(DrawerEdge::Top, &ctx);
                }
                reg.set_open("DP-1", DrawerId::Custom("modal"), true);
                let expected_kbd = if wants_keyboard {
                    KeyboardInteractivity::OnDemand
                } else {
                    KeyboardInteractivity::None
                };
                assert_eq!(reg.keyboard_interactivity("DP-1"), expected_kbd);

                reg.set_fullscreen("DP-1", true);
                let expected_open_fs = !suppress && !pinnable;
                assert_eq!(
                    reg.state("DP-1", DrawerId::Custom("modal")).map(|s| s.open),
                    Some(expected_open_fs)
                );
            }
        }
    }
}

/// Historical regression guards (`57dfdd03`, `4cc1143c`, `f7cc66f1`, `b73ca090`).
#[test]
fn git_log_transient_exclusivity_exclusions_and_popout_overlap() {
    let mut reg = DrawerRegistry::new();
    for id in [DrawerId::Dashboard, DrawerId::Session] {
        reg.register(DrawerDescriptor {
            id,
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
            reserve_when_open: false,
            exclusive_zone: 0,
            hover_thickness: 4.0,
            hover_width: 100.0,
            show_on_hover: true,
            drag_threshold: 24.0,
            radius: 16.0,
            deform_scale: 0.1,
        });
    }
    reg.register(DrawerDescriptor {
        id: DrawerId::Popouts,
        edge: DrawerEdge::Floating,
        ownership: DrawerOwnership::PerScreen,
        enabled: true,
        wants_keyboard: true,
        suppress_on_fullscreen: false,
        is_transient_overlay: false,
        pinnable: false,
        counts_for_notif_room: false,
        in_side_column: false,
        participates_in_blob_group: true,
        reserve_when_open: false,
        exclusive_zone: 0,
        hover_thickness: 0.0,
        hover_width: 100.0,
        show_on_hover: false,
        drag_threshold: 0.0,
        radius: 16.0,
        deform_scale: 0.1,
    });
    reg.register(DrawerDescriptor {
        id: DrawerId::Notifications,
        edge: DrawerEdge::Floating,
        ownership: DrawerOwnership::PerScreen,
        enabled: true,
        wants_keyboard: false,
        suppress_on_fullscreen: false,
        is_transient_overlay: false,
        pinnable: false,
        counts_for_notif_room: false,
        in_side_column: false,
        participates_in_blob_group: true,
        reserve_when_open: false,
        exclusive_zone: 0,
        hover_thickness: 0.0,
        hover_width: 100.0,
        show_on_hover: false,
        drag_threshold: 0.0,
        radius: 16.0,
        deform_scale: 0.0,
    });

    reg.set_open("DP-1", DrawerId::Dashboard, true);
    reg.set_open("DP-1", DrawerId::Session, true);
    assert_eq!(
        reg.state("DP-1", DrawerId::Dashboard).map(|s| s.open),
        Some(false)
    );
    assert_eq!(
        reg.state("DP-1", DrawerId::Session).map(|s| s.open),
        Some(true)
    );

    if let Some(st) = reg.state_mut("DP-1", DrawerId::Popouts) {
        st.region = PanelRegion {
            x: 1400.0,
            y: 0.0,
            width: 300.0,
            height: 200.0,
            non_anim_width: 300.0,
            non_anim_height: 200.0,
            offset_scale: 0.0,
            visible: true,
            ..Default::default()
        };
    }
    if let Some(st) = reg.state_mut("DP-1", DrawerId::Notifications) {
        st.region = PanelRegion {
            x: 1480.0,
            y: 10.0,
            width: 400.0,
            height: 150.0,
            offset_scale: 0.0,
            visible: true,
            ..Default::default()
        };
    }
    assert!(reg.popout_covers_notifications("DP-1"));

    for bar_is_island in [false, true] {
        let mctx = make_ctx(bar_is_island);
        let fallback = if bar_is_island { 0 } else { 8 };
        for edge in [
            DrawerEdge::Top,
            DrawerEdge::Bottom,
            DrawerEdge::Left,
            DrawerEdge::Right,
        ] {
            let mut ex_reg = DrawerRegistry::new();
            ex_reg.register(DrawerDescriptor {
                id: DrawerId::Dock,
                edge,
                ownership: DrawerOwnership::PerScreen,
                enabled: true,
                wants_keyboard: false,
                suppress_on_fullscreen: false,
                is_transient_overlay: false,
                pinnable: false,
                counts_for_notif_room: false,
                in_side_column: false,
                participates_in_blob_group: false,
                reserve_when_open: true,
                exclusive_zone: 56,
                hover_thickness: 0.0,
                hover_width: 100.0,
                show_on_hover: false,
                drag_threshold: 0.0,
                radius: 0.0,
                deform_scale: 0.0,
            });
            ex_reg.ensure_screen("DP-1");
            ex_reg.set_open("DP-1", DrawerId::Dock, true);
            let ex = ex_reg.solve_exclusions("DP-1", &mctx);
            match edge {
                DrawerEdge::Top => {
                    assert_eq!(ex.top_exclusion, 56);
                    assert_eq!(ex.bottom_exclusion, fallback);
                }
                DrawerEdge::Bottom => {
                    assert_eq!(ex.bottom_exclusion, 56);
                    assert_eq!(ex.top_exclusion, fallback);
                }
                DrawerEdge::Left => {
                    assert_eq!(ex.left_exclusion, 56);
                    assert_eq!(ex.right_exclusion, fallback);
                }
                DrawerEdge::Right => {
                    assert_eq!(ex.right_exclusion, 56);
                    assert_eq!(ex.left_exclusion, fallback);
                }
                DrawerEdge::Floating => {}
            }
        }
    }
}
