//! Scrollable containers and list helpers (`Wave 1` — 2 UI items + `LayerSurfaceSpec`).

use iced_core::{Element, Length};
use iced_wgpu::Renderer;
use iced_widget::{column, scrollable};

use crate::components::menus::m3_scrollbar_style;
use crate::theme::UiTheme;

/// Theme-styled scrollable container (`StyledFlickable.qml`).
pub fn styled_scrollable<'a, M: 'a>(
    theme: &UiTheme,
    content: impl Into<Element<'a, M, iced_core::Theme, Renderer>>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let style = m3_scrollbar_style(theme);
    scrollable(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_t, _status| style)
        .into()
}

/// Theme-styled vertical list inside a [`styled_scrollable`] (`StyledListView.qml`).
pub fn styled_list<'a, M: 'a>(
    theme: &UiTheme,
    items: Vec<Element<'a, M, iced_core::Theme, Renderer>>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let list = column(items)
        .spacing(theme.tokens.spacing_small)
        .width(Length::Fill);
    styled_scrollable(theme, list)
}
