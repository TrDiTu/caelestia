//! Core Material 3 surface, text, icon, and header primitives (`Wave 1`).

use iced_core::text::Shaping;
use iced_core::{Border, Color, Element, Length, Padding};
use iced_wgpu::Renderer;
use iced_widget::{button, column, container, stack, text};

use crate::theme::UiTheme;

/// Rounded Material 3 surface container (`StyledRect.qml`).
pub fn styled_rect<'a, M: 'a>(
    theme: &UiTheme,
    content: impl Into<Element<'a, M, iced_core::Theme, Renderer>>,
    background: Color,
    radius: f32,
    border_width: f32,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let outline = theme.outline_variant();
    let on_surface = theme.on_surface();
    container(content)
        .style(move |_t| container::Style {
            background: Some(background.into()),
            text_color: Some(on_surface),
            border: Border {
                color: outline,
                width: border_width,
                radius: radius.into(),
            },
            ..Default::default()
        })
        .into()
}

/// Rounded clipping surface container (`StyledClippingRect.qml`).
pub fn clipping_rect<'a, M: 'a>(
    theme: &UiTheme,
    content: impl Into<Element<'a, M, iced_core::Theme, Renderer>>,
    background: Color,
    radius: f32,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let on_surface = theme.on_surface();
    container(content)
        .clip(true)
        .style(move |_t| container::Style {
            background: Some(background.into()),
            text_color: Some(on_surface),
            border: Border {
                radius: radius.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}

/// Interactive Material 3 hover/press state-layer overlay (`StateLayer.qml`).
pub fn state_layer<'a, M: Clone + 'a>(
    theme: &UiTheme,
    content: impl Into<Element<'a, M, iced_core::Theme, Renderer>>,
    radius: f32,
    on_press: Option<M>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let base_tint = theme.on_surface();
    let overlay_btn = button(
        iced_widget::Space::new()
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .style(move |_t, status| {
        let alpha = match status {
            button::Status::Pressed => 0.14,
            button::Status::Hovered => 0.08,
            _ => 0.0,
        };
        button::Style {
            background: (alpha > 0.0).then_some(
                Color {
                    a: alpha,
                    ..base_tint
                }
                .into(),
            ),
            border: Border {
                radius: radius.into(),
                ..Default::default()
            },
            ..Default::default()
        }
    });
    let hit: Element<'a, M, iced_core::Theme, Renderer> = if let Some(msg) = on_press {
        overlay_btn.on_press(msg).into()
    } else {
        overlay_btn.into()
    };
    stack![content.into(), hit].into()
}

/// Theme-aware text primitive (`StyledText.qml`).
pub fn styled_text<'a, M: 'a>(
    theme: &UiTheme,
    label: impl text::IntoFragment<'a>,
    size_px: f32,
    color: Color,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    text(label)
        .font(theme.sans_font())
        .size(size_px)
        .color(color)
        .into()
}

/// Material Symbols Rounded ligature icon (`MaterialIcon.qml`).
pub fn material_icon<'a, M: 'a>(
    theme: &UiTheme,
    glyph_name: impl text::IntoFragment<'a>,
    size_px: f32,
    color: Color,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    text(glyph_name)
        .font(theme.icon_font())
        .size(size_px)
        .color(color)
        .shaping(Shaping::Advanced)
        .into()
}

/// Section title + optional description header (`SectionHeader.qml`).
pub fn section_header<'a, M: 'a>(
    theme: &UiTheme,
    title: &'a str,
    description: Option<&'a str>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let mut col = column![
        text(title)
            .font(theme.title_font())
            .size(theme.title_size_px())
            .color(theme.on_surface())
    ]
    .spacing(theme.tokens.spacing_extra_small)
    .width(Length::Fill);

    if let Some(desc) = description
        && !desc.is_empty()
    {
        col = col.push(
            text(desc)
                .font(theme.sans_font())
                .size(theme.small_size_px())
                .color(theme.on_surface_variant()),
        );
    }

    container(col)
        .padding(Padding::from([theme.tokens.padding_small, 0.0]))
        .into()
}
