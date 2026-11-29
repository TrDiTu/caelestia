//! Shared composite widgets (`Wave 1` + `Wave 3`).

use std::f32::consts::PI;

use iced_core::{Alignment, Border, Color, Element, Length, Padding, Point, Rectangle};
use iced_wgpu::Renderer;
use iced_widget::canvas::{self, Canvas, Frame, Path, Stroke};
use iced_widget::{Space, column, container, row, stack, text};

use crate::components::buttons::{ButtonVariant, icon_button};
use crate::components::controls::circular_indicator;
use crate::components::effects::m3_shadow;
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

fn cookie_polygon_canvas<'a, M: 'a>(
    color: Color,
    lobes: f32,
    size_px: f32,
    amplitude: f32,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    struct Cookie {
        color: Color,
        lobes: f32,
        amplitude: f32,
    }
    impl<M> canvas::Program<M, iced_core::Theme, Renderer> for Cookie {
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
            let c = Point::new(bounds.width * 0.5, bounds.height * 0.5);
            let max_r = bounds.width.min(bounds.height) * 0.48;
            let steps = 96usize;
            let path = Path::new(|b| {
                for i in 0..=steps {
                    let t = (i as f32 / steps as f32) * 2.0 * PI;
                    let r =
                        max_r * ((1.0 - self.amplitude) + self.amplitude * (self.lobes * t).cos());
                    let pt = Point::new(c.x + r * t.cos(), c.y + r * t.sin());
                    if i == 0 {
                        b.move_to(pt);
                    } else {
                        b.line_to(pt);
                    }
                }
                b.close();
            });
            frame.fill(&path, self.color);
            vec![frame.into_geometry()]
        }
    }

    Canvas::new(Cookie {
        color,
        lobes,
        amplitude,
    })
    .width(Length::Fixed(size_px))
    .height(Length::Fixed(size_px))
    .into()
}

/// 7-column calendar month grid with Cookie9Sided active-day badge (`CalendarMonth.qml`).
pub fn calendar_month<'a, M: Clone + 'a>(
    theme: &UiTheme,
    month_label: &'a str,
    days_in_month: u8,
    first_weekday: u8,
    active_day: u8,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let header = row![
        icon_button(theme, ButtonVariant::Text, "chevron_left", None),
        text(month_label)
            .font(theme.title_font())
            .size(theme.body_size_px())
            .color(theme.primary())
            .width(Length::Fill)
            .align_x(iced_core::alignment::Horizontal::Center),
        icon_button(theme, ButtonVariant::Text, "chevron_right", None),
    ]
    .align_y(Alignment::Center);

    let weekdays = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
        .into_iter()
        .fold(row![].width(Length::Fill).spacing(2.0), |r, day| {
            r.push(
                container(
                    text(day)
                        .font(theme.sans_font())
                        .size(theme.small_size_px())
                        .color(theme.on_surface_variant()),
                )
                .width(Length::FillPortion(1))
                .height(Length::Fixed(20.0))
                .align_x(iced_core::alignment::Horizontal::Center)
                .align_y(iced_core::alignment::Vertical::Center),
            )
        });

    let mut grid = column![header, weekdays].width(Length::Fill).spacing(2.0);
    let offset = (first_weekday % 7) as usize;
    let total_cells = offset + days_in_month as usize;
    let rows_count = total_cells.div_ceil(7);

    for row_idx in 0..rows_count {
        let mut r = row![].width(Length::Fill).spacing(2.0);
        for col_idx in 0..7 {
            let cell = row_idx * 7 + col_idx;
            if cell < offset || cell >= total_cells {
                r = r.push(
                    Space::new()
                        .width(Length::FillPortion(1))
                        .height(Length::Fixed(20.0)),
                );
                continue;
            }
            let day = (cell - offset + 1) as u8;
            let day_str = format!("{day}");
            if day == active_day {
                let badge = cookie_polygon_canvas(theme.primary(), 9.0, 20.0, 0.12);
                let num = container(
                    text(day_str)
                        .font(theme.sans_font())
                        .size(theme.small_size_px())
                        .color(theme.on_primary()),
                )
                .width(Length::Fixed(20.0))
                .height(Length::Fixed(20.0))
                .align_x(iced_core::alignment::Horizontal::Center)
                .align_y(iced_core::alignment::Vertical::Center);
                r = r.push(
                    container(stack![badge, num])
                        .width(Length::FillPortion(1))
                        .height(Length::Fixed(20.0))
                        .align_x(iced_core::alignment::Horizontal::Center)
                        .align_y(iced_core::alignment::Vertical::Center),
                );
            } else {
                r = r.push(
                    container(
                        text(day_str)
                            .font(theme.sans_font())
                            .size(theme.small_size_px())
                            .color(theme.on_surface()),
                    )
                    .width(Length::FillPortion(1))
                    .height(Length::Fixed(20.0))
                    .align_x(iced_core::alignment::Horizontal::Center)
                    .align_y(iced_core::alignment::Vertical::Center),
                );
            }
        }
        grid = grid.push(r);
    }

    let surface = theme.surface_container();
    let radius = theme.tokens.rounding_medium;
    container(grid)
        .width(Length::Fill)
        .padding(4.0)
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

/// Scalloped Cookie12Sided media cover art frame (`CoverArt.qml`).
pub fn cover_art<'a, M: 'a>(
    theme: &UiTheme,
    size_px: f32,
    icon_glyph: &'a str,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let shape = cookie_polygon_canvas(theme.surface_container_high(), 12.0, size_px, 0.08);
    let icon = container(material_icon(
        theme,
        icon_glyph,
        size_px * 0.36,
        theme.on_surface_variant(),
    ))
    .width(Length::Fixed(size_px))
    .height(Length::Fixed(size_px))
    .center_x(Length::Fill)
    .center_y(Length::Fill);
    let shadow = m3_shadow(theme, 2);
    container(stack![shape, icon])
        .style(move |_t| container::Style {
            shadow,
            ..Default::default()
        })
        .into()
}

/// Dock launching spinner + bounce state (`DockLaunchIndicator.qml`).
pub fn dock_launch_indicator<'a, M: 'a>(
    theme: &UiTheme,
    phase_rad: f32,
    size_px: f32,
    visible: bool,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    if !visible {
        return Space::new().width(size_px).height(size_px).into();
    }
    circular_indicator(theme, phase_rad, size_px, 3.0)
}

/// Weather summary card + hourly temperature spline (`WeatherCards.qml`).
pub fn weather_cards<'a, M: 'a>(
    theme: &UiTheme,
    temp_label: &'a str,
    condition_label: &'a str,
    details_label: &'a str,
    hourly_temps: &[f32],
) -> Element<'a, M, iced_core::Theme, Renderer> {
    struct TempSpline {
        points: Vec<f32>,
        line: Color,
    }
    impl<M> canvas::Program<M, iced_core::Theme, Renderer> for TempSpline {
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
            if self.points.len() >= 2 {
                let min_v = self.points.iter().copied().fold(f32::INFINITY, f32::min);
                let max_v = self
                    .points
                    .iter()
                    .copied()
                    .fold(f32::NEG_INFINITY, f32::max);
                let span = (max_v - min_v).abs().max(1.0);
                let pad = 4.0;
                let h = (bounds.height - pad * 2.0).max(1.0);
                let step = bounds.width / (self.points.len() - 1) as f32;
                let path = Path::new(|b| {
                    for (idx, val) in self.points.iter().enumerate() {
                        let x = idx as f32 * step;
                        let y = pad + h * (1.0 - (val - min_v) / span);
                        let pt = Point::new(x, y);
                        if idx == 0 {
                            b.move_to(pt);
                        } else {
                            b.line_to(pt);
                        }
                    }
                });
                frame.stroke(
                    &path,
                    Stroke::default()
                        .with_color(self.line)
                        .with_width(2.0)
                        .with_line_cap(canvas::LineCap::Round),
                );
            }
            vec![frame.into_geometry()]
        }
    }

    let summary = row![
        material_icon(theme, "partly_cloudy_day", 32.0, theme.primary()),
        column![
            row![
                text(temp_label)
                    .font(theme.title_font())
                    .size(theme.title_size_px())
                    .color(theme.on_surface()),
                text(condition_label)
                    .font(theme.sans_font())
                    .size(theme.body_size_px())
                    .color(theme.on_surface()),
            ]
            .spacing(theme.tokens.spacing_small)
            .align_y(Alignment::Center),
            text(details_label)
                .font(theme.sans_font())
                .size(theme.small_size_px())
                .color(theme.on_surface_variant()),
        ]
        .spacing(2.0),
    ]
    .spacing(theme.tokens.spacing_medium)
    .align_y(Alignment::Center);

    let spline = Canvas::new(TempSpline {
        points: hourly_temps.to_vec(),
        line: theme.primary(),
    })
    .width(Length::Fill)
    .height(Length::Fixed(32.0));

    let surface = theme.surface_container();
    let radius = theme.tokens.rounding_medium;
    container(column![summary, spline].spacing(theme.tokens.spacing_small))
        .width(Length::Fill)
        .padding(theme.tokens.padding_medium)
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
