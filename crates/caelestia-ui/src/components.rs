//! Reusable Material 3 `iced` view components grounded in [`UiTheme`].

use iced_core::{Alignment, Border, Element, Length, Padding};
use iced_wgpu::Renderer;
use iced_widget::{button, column, container, progress_bar, row, slider, text, toggler};

use crate::theme::UiTheme;

/// Renders a simple Material 3 card with title, subtitle, and filled + tonal pill buttons.
pub fn m3_sample_card<'a, M: Clone + 'a>(
    theme: &'a UiTheme,
    title: &'a str,
    subtitle: &'a str,
    on_primary_press: M,
    on_secondary_press: M,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let radius = theme.tokens.rounding_medium;
    let pad = theme.tokens.padding_large;
    let gap = theme.tokens.spacing_medium;
    let btn_pad_v = theme.tokens.padding_small;
    let btn_pad_h = theme.tokens.padding_medium;
    let full_r = theme.tokens.rounding_full;
    let font = theme.sans_font();

    let surface_container = theme.surface_container();
    let outline_variant = theme.outline_variant();
    let on_surface = theme.on_surface();
    let on_surface_variant = theme.on_surface_variant();
    let primary = theme.primary();
    let on_primary = theme.on_primary();
    let secondary_container = theme.secondary_container();
    let on_secondary_container = theme.on_secondary_container();

    let primary_btn = button(
        text("Apply")
            .font(font)
            .size(theme.body_size_px())
            .color(on_primary),
    )
    .padding(Padding::from([btn_pad_v, btn_pad_h]))
    .style(move |_t, _status| button::Style {
        background: Some(primary.into()),
        text_color: on_primary,
        border: Border {
            radius: full_r.into(),
            ..Default::default()
        },
        ..Default::default()
    })
    .on_press(on_primary_press);

    let secondary_btn = button(
        text("Dismiss")
            .font(font)
            .size(theme.body_size_px())
            .color(on_secondary_container),
    )
    .padding(Padding::from([btn_pad_v, btn_pad_h]))
    .style(move |_t, _status| button::Style {
        background: Some(secondary_container.into()),
        text_color: on_secondary_container,
        border: Border {
            radius: full_r.into(),
            ..Default::default()
        },
        ..Default::default()
    })
    .on_press(on_secondary_press);

    let content = column![
        text(title)
            .font(font)
            .size(theme.title_size_px())
            .color(on_surface),
        text(subtitle)
            .font(font)
            .size(theme.body_size_px())
            .color(on_surface_variant),
        row![primary_btn, secondary_btn]
            .spacing(gap)
            .align_y(Alignment::Center),
    ]
    .spacing(gap);

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(pad)
        .style(move |_t| container::Style {
            background: Some(surface_container.into()),
            text_color: Some(on_surface),
            border: Border {
                color: outline_variant,
                width: 1.0,
                radius: radius.into(),
            },
            ..Default::default()
        })
        .into()
}

/// Complex multi-control panel combining nested cards, switch, slider, progress bar, and 3 button types.
pub fn m3_complex_control_panel<'a, M: Clone + 'a>(
    theme: &'a UiTheme,
    switch_on: bool,
    slider_val: f32,
    on_toggle: impl Fn(bool) -> M + 'a,
    on_slide: impl Fn(f32) -> M + 'a,
    on_action: M,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let radius = theme.tokens.rounding_medium;
    let pad = theme.tokens.padding_large;
    let gap = theme.tokens.spacing_medium;
    let btn_pad_v = theme.tokens.padding_small;
    let btn_pad_h = theme.tokens.padding_medium;
    let full_r = theme.tokens.rounding_full;
    let font = theme.sans_font();

    let surface_container = theme.surface_container();
    let surface_high = theme.surface_container_high();
    let surface_highest = theme.surface_container_highest();
    let outline_variant = theme.outline_variant();
    let on_surface = theme.on_surface();
    let on_surface_variant = theme.on_surface_variant();
    let primary = theme.primary();
    let on_primary = theme.on_primary();
    let secondary_container = theme.secondary_container();
    let on_secondary_container = theme.on_secondary_container();

    let toggler_size = theme.tokens.font_body_medium + theme.tokens.padding_small * 2.0;
    let slider_rail_w = theme.tokens.spacing_extra_small * 1.5;
    let slider_handle_r = theme.tokens.padding_small;
    let prog_girth = theme.tokens.padding_small;

    let header = row![
        column![
            text("Display & System")
                .font(theme.title_font())
                .size(theme.title_size_px())
                .color(on_surface),
            text("Adaptive Night Light + Brightness")
                .font(font)
                .size(theme.small_size_px())
                .color(on_surface_variant),
        ]
        .spacing(2.0)
        .width(Length::Fill),
        toggler(switch_on)
            .on_toggle(on_toggle)
            .size(toggler_size)
            .style(move |_t, _status| toggler::Style {
                background: if switch_on { primary } else { surface_highest }.into(),
                background_border_width: 0.0,
                background_border_color: outline_variant,
                foreground: if switch_on {
                    on_primary
                } else {
                    on_surface_variant
                }
                .into(),
                foreground_border_width: 0.0,
                foreground_border_color: outline_variant,
                text_color: None,
                border_radius: Some(full_r.into()),
                padding_ratio: 0.2,
            }),
    ]
    .align_y(Alignment::Center);

    let slider_ctrl = slider(0.0..=100.0, slider_val, on_slide)
        .height(toggler_size)
        .style(move |_t, _status| slider::Style {
            rail: slider::Rail {
                backgrounds: (primary.into(), secondary_container.into()),
                width: slider_rail_w,
                border: Border {
                    radius: full_r.into(),
                    ..Default::default()
                },
            },
            handle: slider::Handle {
                shape: slider::HandleShape::Circle {
                    radius: slider_handle_r,
                },
                background: primary.into(),
                border_width: 0.0,
                border_color: primary,
            },
        });

    let prog = progress_bar(0.0..=100.0, 68.0)
        .girth(prog_girth)
        .style(move |_t| progress_bar::Style {
            background: secondary_container.into(),
            bar: primary.into(),
            border: Border {
                radius: full_r.into(),
                ..Default::default()
            },
        });

    let nested_card = container(
        column![
            row![
                text("Brightness")
                    .font(font)
                    .size(theme.body_size_px())
                    .color(on_surface)
                    .width(Length::Fill),
                text("68%")
                    .font(font)
                    .size(theme.small_size_px())
                    .color(primary),
            ]
            .align_y(Alignment::Center),
            slider_ctrl,
            row![
                text("GPU Budget")
                    .font(font)
                    .size(theme.small_size_px())
                    .color(on_surface_variant)
                    .width(Length::Fill),
                text("0.68")
                    .font(font)
                    .size(theme.small_size_px())
                    .color(on_surface_variant),
            ],
            prog,
        ]
        .spacing(theme.tokens.spacing_small),
    )
    .padding(theme.tokens.padding_normal)
    .style(move |_t| container::Style {
        background: Some(surface_high.into()),
        border: Border {
            color: outline_variant,
            width: 1.0,
            radius: radius.into(),
        },
        ..Default::default()
    });

    let filled_btn = button(
        text("Apply")
            .font(font)
            .size(theme.body_size_px())
            .color(on_primary),
    )
    .padding(Padding::from([btn_pad_v, btn_pad_h]))
    .style(move |_t, _| button::Style {
        background: Some(primary.into()),
        text_color: on_primary,
        border: Border {
            radius: full_r.into(),
            ..Default::default()
        },
        ..Default::default()
    })
    .on_press(on_action.clone());

    let tonal_btn = button(
        text("Preset")
            .font(font)
            .size(theme.body_size_px())
            .color(on_secondary_container),
    )
    .padding(Padding::from([btn_pad_v, btn_pad_h]))
    .style(move |_t, _| button::Style {
        background: Some(secondary_container.into()),
        text_color: on_secondary_container,
        border: Border {
            radius: full_r.into(),
            ..Default::default()
        },
        ..Default::default()
    })
    .on_press(on_action.clone());

    let text_btn = button(
        text("Reset")
            .font(font)
            .size(theme.body_size_px())
            .color(primary),
    )
    .padding(Padding::from([btn_pad_v, btn_pad_h]))
    .style(move |_t, _| button::Style {
        background: None,
        text_color: primary,
        border: Border {
            radius: full_r.into(),
            ..Default::default()
        },
        ..Default::default()
    })
    .on_press(on_action);

    let body = column![
        header,
        nested_card,
        row![filled_btn, tonal_btn, text_btn]
            .spacing(gap)
            .align_y(Alignment::Center),
    ]
    .spacing(gap);

    container(body)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(pad)
        .style(move |_t| container::Style {
            background: Some(surface_container.into()),
            text_color: Some(on_surface),
            border: Border {
                color: outline_variant,
                width: 1.0,
                radius: radius.into(),
            },
            ..Default::default()
        })
        .into()
}
