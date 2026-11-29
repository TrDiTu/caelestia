//! Stock-`iced` Material 3 form inputs (`Wave 1` — 4 components).

use iced_core::{Alignment, Border, Color, Element, Length, Padding};
use iced_wgpu::Renderer;
use iced_widget::{checkbox, container, radio, row, text_input};

use crate::components::primitives::material_icon;
use crate::theme::UiTheme;

/// Material 3 checkbox (`CheckBox.qml`).
pub fn m3_checkbox<'a, M: 'a>(
    theme: &UiTheme,
    label: &'a str,
    checked: bool,
    on_toggle: impl Fn(bool) -> M + 'a,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let primary = theme.primary();
    let on_primary = theme.on_primary();
    let outline = theme.outline();
    let on_surface = theme.on_surface();
    let surface = theme.surface_container();

    checkbox(checked)
        .label(label)
        .on_toggle(on_toggle)
        .font(theme.sans_font())
        .text_size(theme.body_size_px())
        .style(move |_t, _status| checkbox::Style {
            background: if checked { primary } else { surface }.into(),
            icon_color: on_primary,
            border: Border {
                color: if checked { primary } else { outline },
                width: 2.0,
                radius: 4.0.into(),
            },
            text_color: Some(on_surface),
        })
        .into()
}

/// Material 3 radio button (`StyledRadioButton.qml`).
pub fn m3_radio_button<'a, V, M>(
    theme: &UiTheme,
    label: &'a str,
    value: V,
    selected: Option<V>,
    on_select: impl FnOnce(V) -> M,
) -> Element<'a, M, iced_core::Theme, Renderer>
where
    V: Copy + Eq,
    M: Clone + 'a,
{
    let primary = theme.primary();
    let on_surface = theme.on_surface();
    let surface = theme.surface_container();

    radio(label, value, selected, on_select)
        .font(theme.sans_font())
        .text_size(theme.body_size_px())
        .style(move |_t, _status| radio::Style {
            background: surface.into(),
            dot_color: primary,
            border_width: 2.0,
            border_color: primary,
            text_color: Some(on_surface),
        })
        .into()
}

/// Base Material 3 text input (`TextFieldBase.qml`).
pub fn text_field_base<'a, M: Clone + 'a>(
    theme: &UiTheme,
    placeholder: &'a str,
    value: &'a str,
    on_input: impl Fn(String) -> M + 'a,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let surface_high = theme.surface_container_high();
    let on_surface = theme.on_surface();
    let on_surface_variant = theme.on_surface_variant();
    let primary = theme.primary();
    let outline = theme.outline_variant();
    let radius = theme.tokens.rounding_small;

    text_input(placeholder, value)
        .on_input(on_input)
        .font(theme.sans_font())
        .size(theme.body_size_px())
        .padding(Padding::from([
            theme.tokens.padding_small,
            theme.tokens.padding_medium,
        ]))
        .style(move |_t, status| text_input::Style {
            background: surface_high.into(),
            border: Border {
                color: if matches!(status, text_input::Status::Focused { .. }) {
                    primary
                } else {
                    outline
                },
                width: 1.0,
                radius: radius.into(),
            },
            icon: on_surface_variant,
            placeholder: on_surface_variant,
            value: on_surface,
            selection: Color { a: 0.3, ..primary },
        })
        .into()
}

/// Pill-shaped search bar with leading `search` icon (`SearchBar.qml`).
pub fn search_bar<'a, M: Clone + 'a>(
    theme: &UiTheme,
    placeholder: &'a str,
    value: &'a str,
    on_input: impl Fn(String) -> M + 'a,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let surface_high = theme.surface_container_high();
    let outline = theme.outline_variant();
    let full_r = theme.tokens.rounding_full;
    let on_surface_variant = theme.on_surface_variant();

    container(
        row![
            material_icon(theme, "search", theme.title_size_px(), on_surface_variant),
            text_field_base(theme, placeholder, value, on_input),
        ]
        .spacing(theme.tokens.spacing_small)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .padding(Padding::from([
        theme.tokens.padding_extra_small,
        theme.tokens.padding_medium,
    ]))
    .style(move |_t| container::Style {
        background: Some(surface_high.into()),
        border: Border {
            color: outline,
            width: 1.0,
            radius: full_r.into(),
        },
        ..Default::default()
    })
    .into()
}
