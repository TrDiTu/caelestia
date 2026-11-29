//! Stock-`iced` Material 3 form inputs (`Wave 1` — 4 components).

use iced_core::{Alignment, Border, Color, Element, Length, Padding, Point, Rectangle};
use iced_wgpu::Renderer;
use iced_widget::canvas::{self, Canvas, Frame, Path};
use iced_widget::{Space, checkbox, column, container, radio, row, stack, text, text_input};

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

/// Outlined Material 3 text field with notched floating label and optional error text (`StyledTextField.qml`).
pub fn m3_text_field<'a, M: Clone + 'a>(
    theme: &UiTheme,
    label: &'a str,
    placeholder: &'a str,
    value: &'a str,
    error_text: Option<&'a str>,
    on_input: impl Fn(String) -> M + 'a,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let is_error = error_text.is_some_and(|e| !e.is_empty());
    let border_col = if is_error {
        theme.error()
    } else {
        theme.outline()
    };
    let label_col = if is_error {
        theme.error()
    } else {
        theme.on_surface_variant()
    };
    let bg_surface = theme.surface();
    let on_surface = theme.on_surface();
    let primary = theme.primary();
    let radius = theme.tokens.rounding_small;

    let input = text_input(placeholder, value)
        .on_input(on_input)
        .font(theme.sans_font())
        .size(theme.body_size_px())
        .padding(Padding::from([
            theme.tokens.padding_small,
            theme.tokens.padding_medium,
        ]))
        .style(move |_t, _status| text_input::Style {
            background: Color::TRANSPARENT.into(),
            border: Border::default(),
            icon: label_col,
            placeholder: label_col,
            value: on_surface,
            selection: Color { a: 0.3, ..primary },
        });

    let boxed = column![
        Space::new().height(8.0),
        container(input)
            .width(Length::Fill)
            .padding(Padding::from([4.0, 4.0]))
            .style(move |_t| container::Style {
                border: Border {
                    color: border_col,
                    width: 1.0,
                    radius: radius.into(),
                },
                ..Default::default()
            }),
    ];

    let notch = row![
        Space::new().width(12.0),
        container(
            text(label)
                .font(theme.sans_font())
                .size(theme.small_size_px())
                .color(label_col),
        )
        .padding(Padding::from([0.0, 4.0]))
        .style(move |_t| container::Style {
            background: Some(bg_surface.into()),
            ..Default::default()
        }),
    ];

    let mut col = column![stack![boxed, notch]].spacing(4.0);
    if let Some(err) = error_text
        && !err.is_empty()
    {
        col = col.push(
            text(err)
                .font(theme.sans_font())
                .size(theme.small_size_px())
                .color(theme.error()),
        );
    }
    col.into()
}

/// Animated/scalloped Material password character mask (`AnimatedPasswordMask.qml`).
pub fn password_mask<'a, M: 'a>(
    theme: &UiTheme,
    char_count: usize,
    dot_size_px: f32,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    struct MaskCanvas {
        count: usize,
        dot_size: f32,
        color: Color,
    }
    impl<M> canvas::Program<M, iced_core::Theme, Renderer> for MaskCanvas {
        type State = ();

        fn draw(
            &self,
            _state: &(),
            renderer: &Renderer,
            _theme: &iced_core::Theme,
            bounds: Rectangle,
            _cursor: iced_core::mouse::Cursor,
        ) -> Vec<canvas::Geometry<Renderer>> {
            let mut frame = Frame::new(renderer, bounds.size());
            let r = self.dot_size * 0.5;
            let step = self.dot_size + 4.0;
            let cy = bounds.height * 0.5;
            for i in 0..self.count {
                let cx = r + i as f32 * step;
                if cx + r <= bounds.width {
                    frame.fill(&Path::circle(Point::new(cx, cy), r), self.color);
                }
            }
            vec![frame.into_geometry()]
        }
    }

    let count = char_count.min(32);
    let total_w = if count == 0 {
        dot_size_px
    } else {
        count as f32 * (dot_size_px + 4.0) - 4.0
    };
    Canvas::new(MaskCanvas {
        count,
        dot_size: dot_size_px,
        color: theme.on_surface(),
    })
    .width(Length::Fixed(total_w))
    .height(Length::Fixed(dot_size_px + 4.0))
    .into()
}
