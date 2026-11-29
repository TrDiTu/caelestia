//! Tier 2 headless integration tests for `caelestia_ui::drawers`.

use caelestia_ui::drawers::{
    BlobGroupLayout, BlobInvertedRectSpec, DrawerAction, ExclusionsInput, ExclusionsState,
    GlobalVisibilities, InputMaskMode, InteractionsConfig, InteractionsState, PanelRegion,
    PanelsLayout, RegionsInput, RegionsSolver,
};
use iced_core::Color;

#[test]
fn end_to_end_drawers_pipeline_respects_exclusions_regions_and_blobs() {
    let mut gv = GlobalVisibilities {
        sidebar_pinned: true,
        ..Default::default()
    };
    gv.ensure_screen("DP-1").bar = true;
    gv.ensure_screen("DP-1").sidebar = true;
    gv.ensure_screen("DP-1").dashboard = true;
    gv.ensure_screen("HDMI-A-1").bar = true;

    gv.set_launcher_open("DP-1", true, "apps");
    assert!(gv.foreign_launcher_open("HDMI-A-1"));
    assert!(gv.screens["DP-1"].launcher);
    assert!(!gv.screens["HDMI-A-1"].launcher);

    let vis = &gv.screens["DP-1"];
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
        sidebar_pinned: gv.sidebar_pinned,
        sidebar_width: 360,
        visibilities: vis,
    });
    assert_eq!(ex.usable_area.x, 8);
    assert_eq!(ex.usable_area.y, 40);
    assert_eq!(ex.usable_area.width, 1920 - 8 - 368);

    let panels = PanelsLayout {
        screen_width: 1920.0,
        screen_height: 1080.0,
        left_margin: 8.0,
        top_margin: 40.0,
        right_margin: 8.0,
        bottom_margin: 8.0,
        bar_is_horizontal: true,
        bar_position: "top".into(),
        dashboard: PanelRegion {
            x: 400.0,
            y: 0.0,
            width: 920.0,
            height: 430.0,
            offset_scale: 0.0,
            visible: true,
            radius: 24.0,
            ..Default::default()
        },
        sidebar: PanelRegion {
            x: 1552.0,
            y: 0.0,
            width: 360.0,
            height: 1032.0,
            offset_scale: 0.0,
            visible: true,
            radius: 20.0,
            ..Default::default()
        },
        ..Default::default()
    };
    assert!((panels.side_column_width() - 360.0).abs() < 0.01);
    assert!(panels.wants_keyboard(vis));

    let mask = RegionsSolver::solve_input_mask(&RegionsInput {
        win_width: 1920.0,
        win_height: 1080.0,
        border_thickness: 8.0,
        clamped_border_thickness: 8.0,
        bar_position: "top",
        bar_clamped_thickness: 40.0,
        bar_island_margin: 0.0,
        bar_is_island: false,
        dock_enabled: false,
        dock_visible: false,
        dock_is_horizontal: true,
        dock_position: "bottom",
        dock_x: 0.0,
        dock_y: 0.0,
        dock_width: 0.0,
        dock_height: 0.0,
        dock_clamped_length: 0.0,
        dock_show_on_hover: false,
        dock_drag_threshold: 20.0,
        dashboard_enabled: true,
        dashboard_hover_thickness: 4.0,
        launcher_enabled: true,
        launcher_hover_thickness: 4.0,
        session_enabled: true,
        sidebar_enabled: true,
        osd_enabled: true,
        osd_show_on_hover: false,
        osd_hover_thickness: 4.0,
        utilities_enabled: true,
        utilities_hover_thickness: 4.0,
        overview_enabled: true,
        overview_hover_top_left: true,
        overview_hover_thickness: 8.0,
        drag_mask_padding: 0.0,
        captures_overlay_input: false,
        sidebar_passthrough: false,
        has_fullscreen: false,
        panels: &panels,
    });
    assert!(matches!(mask, InputMaskMode::Regions(ref r) if r.len() >= 6));

    let blurs = RegionsSolver::solve_blur_rects(&panels);
    assert_eq!(blurs.len(), 2);

    let blobs = BlobGroupLayout::from_panels(
        &panels,
        Color::from_rgb(0.1, 0.1, 0.1),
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
        None,
        None,
    );
    let uniforms = blobs.to_uniforms();
    assert_eq!(uniforms.rect_count, 2);

    let mut inter = InteractionsState::default();
    inter.begin_drag(500.0, 12.0);
    let cfg = InteractionsConfig {
        screen_width: 1920.0,
        screen_height: 1080.0,
        bar_position: "top",
        bar_x: 0.0,
        bar_y: 0.0,
        bar_width: 1920.0,
        bar_height: 40.0,
        bar_clamped_thickness: 40.0,
        panel_rounding: 16.0,
        drag_threshold: 24.0,
    };
    assert_eq!(
        inter.evaluate_vertical_drag(&cfg, 45.0, false, false),
        DrawerAction::OpenDashboard
    );
}
