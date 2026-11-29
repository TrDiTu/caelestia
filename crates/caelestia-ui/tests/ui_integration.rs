//! Headless integration tests for `caelestia-ui` public APIs and WGSL shaders.

use caelestia_config::schema::ConfigRoot;
use caelestia_config::theme::Scheme;
use caelestia_core::ipc::IpcRequest;
use caelestia_ui::shaders::{AMBIENT_GLOW_WGSL, BLOB_GROUP_WGSL, BLOB_RECT_WGSL};
use caelestia_ui::state::{PanelKind, ShellMsg, ShellState};
use caelestia_ui::theme::UiTheme;
use caelestia_wayland::{Anchor, BridgeCommand};

#[test]
fn wgsl_shaders_parse_and_validate_headlessly() -> Result<(), Box<dyn std::error::Error>> {
    for (name, src) in [
        ("blob_rect.wgsl", BLOB_RECT_WGSL),
        ("blob_group.wgsl", BLOB_GROUP_WGSL),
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

#[test]
fn wave1_components_construct_without_panic() {
    use std::path::Path;

    use caelestia_ui::components::*;
    use iced_core::{ContentFit, Length};
    use iced_widget::tooltip;

    let theme = UiTheme::fallback();

    let _rect = styled_rect::<()>(
        &theme,
        styled_text::<()>(&theme, "Hello", theme.body_size_px(), theme.on_surface()),
        theme.surface_container(),
        theme.tokens.rounding_medium,
        1.0,
    );
    let _icon = material_icon::<()>(&theme, "home", theme.title_size_px(), theme.primary());
    let _hdr = section_header::<()>(&theme, "Title", Some("Subtitle"));

    let _c = ColorAnim::lerp(theme.surface(), theme.primary(), 0.5);
    let _off = SpringOffset::lerp(
        SpringOffset::default(),
        SpringOffset { x: 10.0, y: 0.0 },
        0.5,
    );
    let _lazy_off = lazy_animated::<()>(false, || {
        styled_text(&theme, "Hidden", theme.body_size_px(), theme.on_surface())
    });

    let _b1 = text_button(&theme, ButtonVariant::Filled, "Save", Some(()));
    let _b2 = icon_button(&theme, ButtonVariant::Tonal, "settings", Some(()));
    let _b3 = icon_text_button(&theme, ButtonVariant::Outlined, "add", "New", Some(()));
    let _b4 = toggle_button(&theme, true, "Active", Some(()));
    let _b5 = split_button(&theme, "Run", Some(()), Some(()));
    let _b6 = split_button_row(
        &theme,
        vec![text_button(&theme, ButtonVariant::Text, "A", Some(()))],
    );
    let _b7 = setting_reset_button(&theme, Some(()));

    let _cb = m3_checkbox(&theme, "Enable", true, |_| ());
    let _rb = m3_radio_button(&theme, "Option", 1u8, Some(1u8), |_| ());
    let _sb = search_bar(&theme, "Search...", "", |_| ());

    let _row = list_row(
        &theme,
        "Row",
        Some("Sub"),
        None::<iced_core::Element<'_, (), _, _>>,
    );
    let _mi = m3_menu_item(&theme, Some("edit"), "Rename", Some(()));
    let _tt = m3_tooltip::<()>(
        &theme,
        styled_text::<()>(&theme, "Hover", theme.body_size_px(), theme.on_surface()),
        "Tooltip",
        tooltip::Position::Bottom,
    );
    let _pa = pointer_area(
        styled_text(&theme, "Tap", theme.body_size_px(), theme.on_surface()),
        Some(()),
    );
    let _sc = styled_list(&theme, vec![list_row::<()>(&theme, "Item", None, None)]);
    let _sh = m3_shadow(&theme, 2);

    let dummy = Path::new("/nonexistent.png");
    let _img = caching_image::<()>(
        dummy,
        Length::Fixed(32.0),
        Length::Fixed(32.0),
        ContentFit::Cover,
    );
    let _ico = caching_icon::<()>(dummy, 24.0);
    let _fade = fade_image::<()>(dummy, Length::Fixed(32.0), Length::Fixed(32.0), 0.8);

    let _cal = calendar_month_slide::<()>(
        SpringOffset::default(),
        styled_text::<()>(&theme, "Nov", theme.body_size_px(), theme.on_surface()),
    );
    let _dock = dock_item(&theme, "terminal", true, true, Some(()));
    let _ext = extra_indicator::<()>(&theme, 3);

    let _fd = file_dialog(
        &theme,
        "Open File",
        vec!["Home", "Downloads"],
        vec!["notes.md", "config.toml"],
        "config.toml",
        Some(()),
        Some(()),
    );
}

#[test]
fn wave2_custom_components_construct_without_panic() {
    use caelestia_ui::components::*;

    let theme = UiTheme::fallback();

    let _clip = clipping_rect::<()>(
        &theme,
        styled_text::<()>(&theme, "Clip", theme.body_size_px(), theme.on_surface()),
        theme.surface_container(),
        theme.tokens.rounding_medium,
    );
    let _sl = state_layer(
        &theme,
        styled_text::<()>(&theme, "Tap", theme.body_size_px(), theme.on_surface()),
        theme.tokens.rounding_small,
        Some(()),
    );
    let _sw = m3_switch(&theme, true, Some(()));
    let _sli = m3_slider(&theme, 0.0..=100.0, 68.0, |_| ());
    let _fs = filled_slider(&theme, "volume_up", 0.0..=100.0, 65.0, 140.0, |_| ());
    let _sr = slider_row(&theme, "Brightness", "68%", 0.0..=100.0, 68.0, |_| ());
    let _pb = m3_progress_bar::<()>(&theme, 0.68, 8.0);
    let _cp = circular_progress::<()>(&theme, 0.72, 48.0, 5.0);
    let _ci = circular_indicator::<()>(&theme, 0.5, 42.0, 4.0);
    let _li = loading_indicator::<()>(&theme, 44.0, 0.0);
    let _sb = m3_spin_box(&theme, "Scale", "1.0", 0.5..=2.0, 1.0, |_| (), |_| ());
    let _tf = m3_text_field(&theme, "Username", "Enter", "ladybug", None, |_| ());
    let _tr = toggle_row(&theme, "Blur", Some("Enable blur"), true, Some(()));
    let _ar = app_stream_row(&theme, "Firefox", 0.75, |_| ());
    let _mn = m3_menu(
        &theme,
        vec![m3_menu_item(&theme, Some("edit"), "Rename", Some(()))],
        180.0,
    );
}

#[test]
fn wave3_specialized_components_construct_without_panic() {
    use caelestia_ui::components::*;
    use iced_core::Length;

    let theme = UiTheme::fallback();

    let _logo = caelestia_logo::<()>(&theme, 80.0);
    let _pm = password_mask::<()>(&theme, 6, 12.0);
    let _fs = fade_scrollable::<()>(
        &theme,
        24.0,
        styled_text::<()>(&theme, "Scroll", theme.body_size_px(), theme.on_surface()),
    );
    let _fl = fade_list::<()>(
        &theme,
        24.0,
        vec![list_row::<()>(&theme, "Row", None, None)],
    );
    let _glow = ambient_glow::<()>(
        &theme,
        theme.primary(),
        0.8,
        styled_text::<()>(&theme, "Glow", theme.body_size_px(), theme.on_surface()),
    );
    let _ib = inner_border::<()>(
        theme.outline(),
        2.0,
        theme.tokens.rounding_medium,
        styled_text::<()>(&theme, "Inner", theme.body_size_px(), theme.on_surface()),
    );
    let _col = colouriser::<()>(
        theme.primary(),
        0.35,
        theme.tokens.rounding_medium,
        styled_text::<()>(&theme, "Tint", theme.body_size_px(), theme.on_surface()),
    );
    let _ci = coloured_icon::<()>(&theme, "palette", 24.0, theme.primary());
    let _am = alpha_mask::<()>(
        &theme,
        16.0,
        styled_text::<()>(&theme, "Mask", theme.body_size_px(), theme.on_surface()),
    );

    // Oversized >16384px RGBA buffer must fall back safely without panic
    let _ai_oversized = animated_image::<()>(
        &theme,
        Some((20_000, 20_000, vec![])),
        None,
        Length::Fixed(64.0),
        Length::Fixed(64.0),
        true,
    );
    let _mv = media_view::<()>(&theme, None, Length::Fixed(120.0), Length::Fixed(80.0), 0.2);
    let _vp = video_player::<()>(
        &theme,
        None,
        Length::Fixed(160.0),
        Length::Fixed(90.0),
        false,
    );
    let _wp = window_preview::<()>(
        &theme,
        "Firefox",
        None,
        Length::Fixed(160.0),
        Length::Fixed(100.0),
    );
    let _cal = calendar_month::<()>(&theme, "November 2026", 30, 0, 29);
    let _ca = cover_art::<()>(&theme, 96.0, "album");
    let _dl = dock_launch_indicator::<()>(&theme, 0.5, 24.0, true);
    let _wc = weather_cards::<()>(
        &theme,
        "22°C",
        "Partly Cloudy",
        "Feels like 21°C • Wind 8 km/h",
        &[19.0, 20.0, 22.0, 23.0, 21.0, 19.0],
    );
}

#[test]
fn dashboard_view_constructs_all_tabs_without_panic() {
    use caelestia_ui::surfaces::dashboard::{DashboardState, DashboardTab, dashboard_view};

    let theme = UiTheme::fallback();
    for tab in [
        DashboardTab::Dash,
        DashboardTab::Media,
        DashboardTab::Performance,
        DashboardTab::Weather,
        DashboardTab::Notes,
    ] {
        let state = DashboardState {
            active_tab: tab,
            ..Default::default()
        };
        let _view = dashboard_view(&theme, &state, DashboardTab::from_index);
    }
}
