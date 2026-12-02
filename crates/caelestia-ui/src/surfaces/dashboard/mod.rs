//! Dashboard surface (`shell/modules/dashboard/Content.qml` & `Tabs.qml`).

pub mod dash;

use caelestia_config::schema::{ConfigRoot, DashboardConfig};
use caelestia_config::theme::Tokens;
use iced_core::{Alignment, Element, Length};
use iced_wgpu::Renderer;
use iced_widget::{Space, column, container};

use crate::components::{TabItem, dashboard_tabs, styled_rect, styled_text};
use crate::drawers::{DrawerDescriptor, DrawerEdge, DrawerId, DrawerOwnership};
use crate::theme::UiTheme;
use dash::{DashState, dash_view_with_config};

/// Declarative drawer registration for Dashboard (`1` descriptor drives `DrawerRegistry`).
#[must_use]
pub fn drawer_descriptor(config: &ConfigRoot) -> DrawerDescriptor {
    let tokens = Tokens::from_appearance(&config.appearance);
    DrawerDescriptor {
        id: DrawerId::Dashboard,
        edge: DrawerEdge::Top,
        ownership: DrawerOwnership::PerScreen,
        enabled: config.dashboard.enabled,
        wants_keyboard: true,
        suppress_on_fullscreen: true,
        is_transient_overlay: true,
        pinnable: false,
        counts_for_notif_room: false,
        in_side_column: false,
        participates_in_blob_group: true,
        reserve_when_open: false,
        exclusive_zone: 0,
        hover_thickness: config.dashboard.clamped_hover_thickness(),
        hover_width: config.dashboard.clamped_hover_width(),
        show_on_hover: config.dashboard.show_on_hover,
        drag_threshold: config.dashboard.clamped_drag_threshold(),
        radius: tokens.rounding_extra_large,
        deform_scale: (0.1 * config.appearance.deform_scale as f32) / 10000.0,
    }
}

/// Computes the Dashboard drawer's logical `(width, height)` strictly from [`Tokens`].
#[must_use]
pub fn dashboard_panel_size(tokens: &Tokens) -> (f32, f32) {
    let w = tokens.dashboard_weather_width
        + tokens.dashboard_user_width
        + tokens.dashboard_media_width
        + tokens.spacing_medium * 2.0
        + tokens.padding_large * 2.0;
    let top_row_h = (tokens.osd_slider_height - tokens.spacing_small).max(140.0);
    let resources_h = tokens.dashboard_resource_size * 3.0
        + tokens.spacing_medium * 2.0
        + tokens.padding_large * 2.0
        + tokens.padding_medium;
    let tabs_h = tokens.font_large
        + tokens.font_body_small
        + tokens.spacing_extra_small
        + tokens.padding_small * 2.0;
    let h = top_row_h
        + tokens.spacing_medium
        + resources_h
        + tokens.spacing_medium
        + tabs_h
        + tokens.padding_large * 2.0;
    (w.round(), h.round())
}

/// Available tabs in the Dashboard (`Content.qml`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DashboardTab {
    #[default]
    Dash = 0,
    Media = 1,
    Performance = 2,
    Weather = 3,
    Notes = 4,
    Terminal = 5,
}

impl DashboardTab {
    /// Converts a tab bar index into a `DashboardTab`.
    #[must_use]
    pub const fn from_index(index: usize) -> Self {
        match index {
            1 => Self::Media,
            2 => Self::Performance,
            3 => Self::Weather,
            4 => Self::Notes,
            5 => Self::Terminal,
            _ => Self::Dash,
        }
    }
}

/// Complete view model for the Dashboard drawer.
#[derive(Debug, Clone, Default)]
pub struct DashboardState {
    pub active_tab: DashboardTab,
    pub dash: DashState,
}

/// Returns enabled Dashboard tabs in display order according to [`DashboardConfig`].
#[must_use]
pub fn enabled_tabs(cfg: &DashboardConfig) -> Vec<(DashboardTab, TabItem<'static>)> {
    let all = [
        (
            cfg.show_dashboard,
            DashboardTab::Dash,
            TabItem {
                icon: "dashboard",
                label: "Dashboard",
            },
        ),
        (
            cfg.show_media,
            DashboardTab::Media,
            TabItem {
                icon: "queue_music",
                label: "Media",
            },
        ),
        (
            cfg.show_performance,
            DashboardTab::Performance,
            TabItem {
                icon: "speed",
                label: "Performance",
            },
        ),
        (
            cfg.show_weather,
            DashboardTab::Weather,
            TabItem {
                icon: "cloud",
                label: "Weather",
            },
        ),
        (
            cfg.show_notes,
            DashboardTab::Notes,
            TabItem {
                icon: "sticky_note_2",
                label: "Notes",
            },
        ),
        (
            cfg.show_terminal,
            DashboardTab::Terminal,
            TabItem {
                icon: "terminal",
                label: "Terminal",
            },
        ),
    ];
    all.into_iter()
        .filter(|(enabled, _, _)| *enabled)
        .map(|(_, tab, item)| (tab, item))
        .collect()
}

fn placeholder_tab<'a, M: 'a>(
    theme: &UiTheme,
    title: &'a str,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let inner = container(styled_text(
        theme,
        title,
        theme.tokens.font_large,
        theme.on_surface_variant(),
    ))
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(iced_core::alignment::Horizontal::Center)
    .align_y(iced_core::alignment::Vertical::Center);
    styled_rect(
        theme,
        inner,
        theme.surface_container(),
        theme.tokens.rounding_large,
        0.0,
    )
}

/// Renders the full Dashboard (`Tabs` + active tab content) driven by `ConfigRoot`.
#[must_use]
pub fn dashboard_view_with_config<'a, M: Clone + 'a>(
    theme: &'a UiTheme,
    config: &'a ConfigRoot,
    state: &'a DashboardState,
    on_tab_select: impl Fn(usize) -> M + 'a,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let enabled = enabled_tabs(&config.dashboard);
    if enabled.is_empty() {
        return Space::new().into();
    }
    let active_pos = enabled
        .iter()
        .position(|(t, _)| *t == state.active_tab)
        .unwrap_or(0);
    let active_tab = enabled[active_pos].0;
    let items: Vec<TabItem<'static>> = enabled.iter().map(|(_, item)| *item).collect();
    let tab_ids: Vec<DashboardTab> = enabled.iter().map(|(tab, _)| *tab).collect();

    let tabs = dashboard_tabs(theme, &items, active_pos, move |idx| {
        let mapped = tab_ids.get(idx).copied().unwrap_or(DashboardTab::Dash);
        on_tab_select(mapped as usize)
    });
    let body = match active_tab {
        DashboardTab::Dash => dash_view_with_config(theme, config, &state.dash),
        DashboardTab::Media => placeholder_tab(theme, "Media (placeholder)"),
        DashboardTab::Performance => placeholder_tab(theme, "Performance (placeholder)"),
        DashboardTab::Weather => placeholder_tab(theme, "Weather (placeholder)"),
        DashboardTab::Notes => placeholder_tab(theme, "Notes (placeholder)"),
        DashboardTab::Terminal => placeholder_tab(theme, "Terminal (placeholder)"),
    };

    let content = column![tabs, body]
        .spacing(theme.tokens.spacing_medium)
        .align_x(Alignment::Center)
        .width(Length::Fill)
        .height(Length::Fill);

    container(content)
        .padding(theme.tokens.padding_large)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Renders the full Dashboard using default [`ConfigRoot`] settings.
#[must_use]
pub fn dashboard_view<'a, M: Clone + 'a>(
    theme: &'a UiTheme,
    state: &'a DashboardState,
    on_tab_select: impl Fn(usize) -> M + 'a,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let default_cfg = ConfigRoot::default();
    let enabled = enabled_tabs(&default_cfg.dashboard);
    let items: Vec<TabItem<'static>> = enabled.iter().map(|(_, item)| *item).collect();
    let active_pos = enabled
        .iter()
        .position(|(t, _)| *t == state.active_tab)
        .unwrap_or(0);
    let active_tab = enabled
        .get(active_pos)
        .map_or(DashboardTab::Dash, |(t, _)| *t);

    let tabs = dashboard_tabs(theme, &items, active_pos, on_tab_select);
    let body = match active_tab {
        DashboardTab::Dash => dash_view_with_config(theme, &default_cfg, &state.dash),
        DashboardTab::Media => placeholder_tab(theme, "Media (placeholder)"),
        DashboardTab::Performance => placeholder_tab(theme, "Performance (placeholder)"),
        DashboardTab::Weather => placeholder_tab(theme, "Weather (placeholder)"),
        DashboardTab::Notes => placeholder_tab(theme, "Notes (placeholder)"),
        DashboardTab::Terminal => placeholder_tab(theme, "Terminal (placeholder)"),
    };

    let content = column![tabs, body]
        .spacing(theme.tokens.spacing_medium)
        .align_x(Alignment::Center)
        .width(Length::Fill)
        .height(Length::Fill);

    container(content)
        .padding(theme.tokens.padding_large)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
