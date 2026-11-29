//! Shared composite widgets (`Wave 1` — 3 components).

use iced_core::{Alignment, Border, Element, Length, Padding};
use iced_wgpu::Renderer;
use iced_widget::{Space, column, container, row, text};

use crate::components::buttons::{ButtonVariant, icon_button};
use crate::components::motion::SpringOffset;
use crate::components::primitives::material_icon;
use crate::theme::UiTheme;

/// Calendar month slide transition wrapper (`CalendarMonthSlide.qml`).
pub fn calendar_month_slide<'a, M: 'a>(
    _offset: SpringOffset,
    content: impl Into<Element<'a, M, iced_core::Theme, Renderer>>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    container(content).width(Length::Fill).into()
}

/// Dock pinned/running item pill (`DockItem.qml`).
pub fn dock_item<'a, M: Clone + 'a>(
    theme: &UiTheme,
    icon_glyph: &'a str,
    running: bool,
    focused: bool,
    on_press: Option<M>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let dot_color = if focused {
        theme.primary()
    } else {
        theme.on_surface_variant()
    };
    let indicator: Element<'a, M, iced_core::Theme, Renderer> = if running {
        let dot_w = if focused { 16.0 } else { 6.0 };
        let full_r = theme.tokens.rounding_full;
        container(Space::new().width(dot_w).height(4.0))
            .style(move |_t| container::Style {
                background: Some(dot_color.into()),
                border: Border {
                    radius: full_r.into(),
                    ..Default::default()
                },
                ..Default::default()
            })
            .into()
    } else {
        Space::new().width(6.0).height(4.0).into()
    };

    column![
        icon_button(theme, ButtonVariant::Tonal, icon_glyph, on_press),
        indicator,
    ]
    .spacing(theme.tokens.spacing_extra_small)
    .align_x(Alignment::Center)
    .into()
}

/// Overflow/extra indicator pill (`ExtraIndicator.qml`).
pub fn extra_indicator<'a, M: 'a>(
    theme: &UiTheme,
    count: usize,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let bg = theme.secondary_container();
    let fg = theme.on_secondary_container();
    let full_r = theme.tokens.rounding_full;
    let label = format!("+{count}");

    container(
        row![
            material_icon(theme, "more_horiz", theme.small_size_px(), fg),
            text(label)
                .font(theme.sans_font())
                .size(theme.small_size_px())
                .color(fg),
        ]
        .spacing(theme.tokens.spacing_extra_small)
        .align_y(Alignment::Center),
    )
    .padding(Padding::from([
        theme.tokens.padding_extra_small,
        theme.tokens.padding_small,
    ]))
    .style(move |_t| container::Style {
        background: Some(bg.into()),
        text_color: Some(fg),
        border: Border {
            radius: full_r.into(),
            ..Default::default()
        },
        ..Default::default()
    })
    .into()
}
