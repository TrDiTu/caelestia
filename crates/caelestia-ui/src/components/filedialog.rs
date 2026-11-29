//! File dialog layout and components (`Wave 1` — 7 components).

use iced_core::{Alignment, Border, Element, Length, Padding};
use iced_wgpu::Renderer;
use iced_widget::{column, container, row, text};

use crate::components::buttons::{ButtonVariant, icon_button, text_button};
use crate::components::containers::styled_list;
use crate::components::menus::list_row;
use crate::components::primitives::material_icon;
use crate::theme::UiTheme;

/// Shared dimensions for the file dialog (`Sizes.qml`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FileDialogMetrics {
    pub width: f32,
    pub height: f32,
    pub sidebar_width: f32,
}

impl Default for FileDialogMetrics {
    fn default() -> Self {
        Self {
            width: 784.0,
            height: 520.0,
            sidebar_width: 200.0,
        }
    }
}

/// Top path/navigation header bar (`HeaderBar.qml`).
pub fn file_dialog_header<'a, M: Clone + 'a>(
    theme: &UiTheme,
    title: &'a str,
    on_up: Option<M>,
    on_close: Option<M>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    row![
        icon_button(theme, ButtonVariant::Text, "arrow_upward", on_up),
        text(title)
            .font(theme.title_font())
            .size(theme.title_size_px())
            .color(theme.on_surface())
            .width(Length::Fill),
        icon_button(theme, ButtonVariant::Text, "close", on_close),
    ]
    .spacing(theme.tokens.spacing_small)
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}

/// Places sidebar (`Sidebar.qml`).
pub fn file_dialog_sidebar<'a, M: 'a>(
    theme: &UiTheme,
    places: Vec<&'a str>,
    metrics: FileDialogMetrics,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let rows: Vec<Element<'a, M, iced_core::Theme, Renderer>> = places
        .into_iter()
        .map(|name| list_row(theme, name, None, None))
        .collect();
    let surface_low = theme.surface_container_low();
    let radius = theme.tokens.rounding_medium;

    container(styled_list(theme, rows))
        .width(Length::Fixed(metrics.sidebar_width))
        .height(Length::Fill)
        .padding(theme.tokens.padding_small)
        .style(move |_t| container::Style {
            background: Some(surface_low.into()),
            border: Border {
                radius: radius.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}

/// Folder directory listing (`FolderContents.qml`).
pub fn file_dialog_contents<'a, M: 'a>(
    theme: &UiTheme,
    entries: Vec<&'a str>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let rows: Vec<Element<'a, M, iced_core::Theme, Renderer>> = entries
        .into_iter()
        .map(|entry| list_row(theme, entry, None, None))
        .collect();
    styled_list(theme, rows)
}

/// Selected file summary bar (`CurrentItem.qml`).
pub fn file_dialog_current_item<'a, M: 'a>(
    theme: &UiTheme,
    selected_name: &'a str,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let surface_high = theme.surface_container_high();
    let radius = theme.tokens.rounding_small;
    let fg = theme.on_surface();

    container(
        row![
            material_icon(theme, "description", theme.body_size_px(), fg),
            text(selected_name)
                .font(theme.sans_font())
                .size(theme.body_size_px())
                .color(fg),
        ]
        .spacing(theme.tokens.spacing_small)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding(Padding::from([
        theme.tokens.padding_small,
        theme.tokens.padding_medium,
    ]))
    .style(move |_t| container::Style {
        background: Some(surface_high.into()),
        border: Border {
            radius: radius.into(),
            ..Default::default()
        },
        ..Default::default()
    })
    .into()
}

/// Confirm / Cancel action row (`DialogButtons.qml`).
pub fn file_dialog_buttons<'a, M: Clone + 'a>(
    theme: &UiTheme,
    confirm_label: &'a str,
    on_cancel: Option<M>,
    on_confirm: Option<M>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    row![
        text_button(theme, ButtonVariant::Text, "Cancel", on_cancel),
        text_button(theme, ButtonVariant::Filled, confirm_label, on_confirm),
    ]
    .spacing(theme.tokens.spacing_small)
    .align_y(Alignment::Center)
    .into()
}

/// Full Material 3 file dialog composition (`FileDialog.qml`).
pub fn file_dialog<'a, M: Clone + 'a>(
    theme: &UiTheme,
    title: &'a str,
    places: Vec<&'a str>,
    entries: Vec<&'a str>,
    selected_name: &'a str,
    on_cancel: Option<M>,
    on_confirm: Option<M>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let metrics = FileDialogMetrics::default();
    let surface = theme.surface_container();
    let outline = theme.outline_variant();
    let radius = theme.tokens.rounding_large;

    container(
        column![
            file_dialog_header(theme, title, None, on_cancel.clone()),
            row![
                file_dialog_sidebar(theme, places, metrics),
                file_dialog_contents(theme, entries),
            ]
            .spacing(theme.tokens.spacing_medium)
            .height(Length::Fill),
            row![
                file_dialog_current_item(theme, selected_name),
                file_dialog_buttons(theme, "Open", on_cancel, on_confirm),
            ]
            .spacing(theme.tokens.spacing_medium)
            .align_y(Alignment::Center),
        ]
        .spacing(theme.tokens.spacing_medium),
    )
    .width(Length::Fixed(metrics.width))
    .height(Length::Fixed(metrics.height))
    .padding(theme.tokens.padding_large)
    .style(move |_t| container::Style {
        background: Some(surface.into()),
        border: Border {
            color: outline,
            width: 1.0,
            radius: radius.into(),
        },
        ..Default::default()
    })
    .into()
}
