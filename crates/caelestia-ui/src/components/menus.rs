//! Lists, menu items, tooltips, pointer areas, and scrollbar styles (`Wave 1` — 5 components).

use iced_core::{Alignment, Border, Element, Length, Padding};
use iced_wgpu::Renderer;
use iced_widget::{button, column, container, mouse_area, row, scrollable, text, tooltip};

use crate::components::controls::{m3_slider, m3_switch};
use crate::components::effects::m3_shadow;
use crate::components::primitives::material_icon;
use crate::theme::UiTheme;

/// Standard Material 3 settings/list row (`ListRow.qml`).
pub fn list_row<'a, M: 'a>(
    theme: &UiTheme,
    title: &'a str,
    subtitle: Option<&'a str>,
    trailing: Option<Element<'a, M, iced_core::Theme, Renderer>>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let mut text_col = column![
        text(title)
            .font(theme.sans_font())
            .size(theme.body_size_px())
            .color(theme.on_surface())
    ]
    .spacing(2.0)
    .width(Length::Fill);

    if let Some(sub) = subtitle
        && !sub.is_empty()
    {
        text_col = text_col.push(
            text(sub)
                .font(theme.sans_font())
                .size(theme.small_size_px())
                .color(theme.on_surface_variant()),
        );
    }

    let mut r = row![text_col]
        .spacing(theme.tokens.spacing_medium)
        .align_y(Alignment::Center)
        .width(Length::Fill);
    if let Some(t) = trailing {
        r = r.push(t);
    }

    let surface = theme.surface_container();
    let radius = theme.tokens.rounding_medium;
    container(r)
        .width(Length::Fill)
        .padding(Padding::from([
            theme.tokens.padding_small,
            theme.tokens.padding_medium,
        ]))
        .style(move |_t| container::Style {
            background: Some(surface.into()),
            border: Border {
                radius: radius.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}

/// Interactive menu item row (`MenuItem.qml`).
pub fn m3_menu_item<'a, M: Clone + 'a>(
    theme: &UiTheme,
    icon: Option<&'a str>,
    label: &'a str,
    on_press: Option<M>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let fg = theme.on_surface();
    let hover_bg = theme.surface_container_highest();
    let radius = theme.tokens.rounding_small;

    let mut content = row![]
        .spacing(theme.tokens.spacing_small)
        .align_y(Alignment::Center);
    if let Some(glyph) = icon {
        content = content.push(material_icon(theme, glyph, theme.body_size_px(), fg));
    }
    content = content.push(
        text(label)
            .font(theme.sans_font())
            .size(theme.body_size_px())
            .color(fg),
    );

    let mut btn = button(content)
        .width(Length::Fill)
        .padding(Padding::from([
            theme.tokens.padding_small,
            theme.tokens.padding_medium,
        ]))
        .style(move |_t, status| button::Style {
            background: matches!(status, button::Status::Hovered | button::Status::Pressed)
                .then_some(hover_bg.into()),
            text_color: fg,
            border: Border {
                radius: radius.into(),
                ..Default::default()
            },
            ..Default::default()
        });
    if let Some(msg) = on_press {
        btn = btn.on_press(msg);
    }
    btn.into()
}

/// Material 3 tooltip wrapper (`Tooltip.qml`).
pub fn m3_tooltip<'a, M: 'a>(
    theme: &UiTheme,
    target: impl Into<Element<'a, M, iced_core::Theme, Renderer>>,
    tip: &'a str,
    position: tooltip::Position,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let bg = theme.surface_container_highest();
    let fg = theme.on_surface();
    let outline = theme.outline_variant();
    let radius = theme.tokens.rounding_small;

    tooltip(
        target,
        container(
            text(tip)
                .font(theme.sans_font())
                .size(theme.small_size_px())
                .color(fg),
        )
        .padding(Padding::from([
            theme.tokens.padding_extra_small,
            theme.tokens.padding_small,
        ]))
        .style(move |_t| container::Style {
            background: Some(bg.into()),
            text_color: Some(fg),
            border: Border {
                color: outline,
                width: 1.0,
                radius: radius.into(),
            },
            ..Default::default()
        }),
        position,
    )
    .into()
}

/// Pointer/click area wrapper (`CustomMouseArea.qml`).
pub fn pointer_area<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M, iced_core::Theme, Renderer>>,
    on_press: Option<M>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let mut ma = mouse_area(content);
    if let Some(msg) = on_press {
        ma = ma.on_press(msg);
    }
    ma.into()
}

/// Material 3 scrollbar style helper (`StyledScrollBar.qml`).
#[must_use]
pub fn m3_scrollbar_style(theme: &UiTheme) -> scrollable::Style {
    let rail_bg = theme.surface_container();
    let scroller_bg = theme.outline();
    let full_r = theme.tokens.rounding_full;
    let rail = scrollable::Rail {
        background: Some(rail_bg.into()),
        border: Border {
            radius: full_r.into(),
            ..Default::default()
        },
        scroller: scrollable::Scroller {
            background: scroller_bg.into(),
            border: Border {
                radius: full_r.into(),
                ..Default::default()
            },
        },
    };
    scrollable::Style {
        container: container::Style::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
        auto_scroll: scrollable::AutoScroll {
            background: rail_bg.into(),
            border: Border::default(),
            shadow: iced_core::Shadow::default(),
            icon: scroller_bg,
        },
    }
}

/// Settings row with an embedded [`m3_switch`] (`ToggleRow.qml`).
pub fn toggle_row<'a, M: Clone + 'a>(
    theme: &UiTheme,
    title: &'a str,
    subtitle: Option<&'a str>,
    checked: bool,
    on_toggle: Option<M>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    list_row(
        theme,
        title,
        subtitle,
        Some(m3_switch(theme, checked, on_toggle)),
    )
}

/// Audio stream volume row with app icon + [`m3_slider`] (`AppStreamRow.qml`).
pub fn app_stream_row<'a, M: Clone + 'a>(
    theme: &UiTheme,
    app_name: &'a str,
    volume: f32,
    on_change: impl Fn(f32) -> M + 'a,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let surface = theme.surface_container();
    let radius = theme.tokens.rounding_medium;
    let pct = format!("{}%", (volume * 100.0).round() as i32);

    container(
        column![
            row![
                material_icon(theme, "volume_up", theme.body_size_px(), theme.primary()),
                text(app_name)
                    .font(theme.sans_font())
                    .size(theme.body_size_px())
                    .color(theme.on_surface())
                    .width(Length::Fill),
                text(pct)
                    .font(theme.sans_font())
                    .size(theme.small_size_px())
                    .color(theme.on_surface_variant()),
            ]
            .spacing(theme.tokens.spacing_small)
            .align_y(Alignment::Center),
            m3_slider(theme, 0.0..=1.0, volume, on_change),
        ]
        .spacing(theme.tokens.spacing_extra_small),
    )
    .width(Length::Fill)
    .padding(Padding::from([
        theme.tokens.padding_small,
        theme.tokens.padding_medium,
    ]))
    .style(move |_t| container::Style {
        background: Some(surface.into()),
        border: Border {
            radius: radius.into(),
            ..Default::default()
        },
        ..Default::default()
    })
    .into()
}

/// Elevated Material 3 popup menu container (`Menu.qml`).
pub fn m3_menu<'a, M: 'a>(
    theme: &UiTheme,
    items: Vec<Element<'a, M, iced_core::Theme, Renderer>>,
    width_px: f32,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let surface = theme.surface_container();
    let outline = theme.outline_variant();
    let radius = theme.tokens.rounding_medium;
    let shadow = m3_shadow(theme, 3);

    container(column(items).spacing(2.0).width(Length::Fill))
        .width(Length::Fixed(width_px))
        .padding(theme.tokens.padding_extra_small)
        .style(move |_t| container::Style {
            background: Some(surface.into()),
            border: Border {
                color: outline,
                width: 1.0,
                radius: radius.into(),
            },
            shadow,
            ..Default::default()
        })
        .into()
}
