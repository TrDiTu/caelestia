//! Dashboard surface (`shell/modules/dashboard/Content.qml` & `Tabs.qml`).

pub mod dash;

use iced_core::{Alignment, Element, Length};
use iced_wgpu::Renderer;
use iced_widget::{column, container};

use crate::components::{TabItem, dashboard_tabs, styled_rect, styled_text};
use crate::theme::UiTheme;
use dash::{DashState, dash_view};

/// Available tabs in the Dashboard (`Content.qml`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DashboardTab {
    #[default]
    Dash = 0,
    Media = 1,
    Performance = 2,
    Weather = 3,
    Notes = 4,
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

const DASHBOARD_TABS: [TabItem<'static>; 5] = [
    TabItem {
        icon: "dashboard",
        label: "Dashboard",
    },
    TabItem {
        icon: "queue_music",
        label: "Media",
    },
    TabItem {
        icon: "speed",
        label: "Performance",
    },
    TabItem {
        icon: "cloud",
        label: "Weather",
    },
    TabItem {
        icon: "sticky_note_2",
        label: "Notes",
    },
];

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

/// Renders the full Dashboard (`Tabs` + active tab content).
#[must_use]
pub fn dashboard_view<'a, M: Clone + 'a>(
    theme: &'a UiTheme,
    state: &'a DashboardState,
    on_tab_select: impl Fn(usize) -> M + 'a,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let tabs = dashboard_tabs(
        theme,
        &DASHBOARD_TABS,
        state.active_tab as usize,
        on_tab_select,
    );
    let body = match state.active_tab {
        DashboardTab::Dash => dash_view(theme, &state.dash),
        DashboardTab::Media => placeholder_tab(theme, "Media (placeholder)"),
        DashboardTab::Performance => placeholder_tab(theme, "Performance (placeholder)"),
        DashboardTab::Weather => placeholder_tab(theme, "Weather (placeholder)"),
        DashboardTab::Notes => placeholder_tab(theme, "Notes (placeholder)"),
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
