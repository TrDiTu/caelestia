//! Core Material 3 surface, text, icon, and header primitives (`Wave 1`).

use iced_core::text::Shaping;
use iced_core::{Border, Color, Element, Length, Padding};
use iced_wgpu::Renderer;
use iced_widget::{column, container, text};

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
