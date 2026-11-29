//! Custom Material 3 Expressive controls (`Wave 2` — sliders, switches, progress, spinners).

use std::f32::consts::PI;

use iced_core::alignment::{Horizontal, Vertical};
use iced_core::{Alignment, Border, Color, Element, Length, Padding, Point, Rectangle, Size};
use iced_wgpu::Renderer;
use iced_widget::canvas::{self, Canvas, Frame, Path, Stroke};
use iced_widget::{
    Space, column, container, mouse_area, row, slider, stack, text, vertical_slider,
};

use crate::components::effects::m3_shadow;
use crate::components::inputs::text_field_base;
use crate::components::primitives::material_icon;
use crate::theme::UiTheme;

struct SwitchCanvas {
    checked: bool,
    track: Color,
    knob: Color,
    outline: Color,
    show_outline: bool,
}

impl<M> canvas::Program<M, iced_core::Theme, Renderer> for SwitchCanvas {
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
        let h = bounds.height;
        let w = bounds.width;
        let r = h * 0.5;

        // Pill track
        let track_path = rounded_rect_path(Point::ORIGIN, Size::new(w, h), r);
        frame.fill(&track_path, self.track);
        if self.show_outline {
            frame.stroke(
                &track_path,
                Stroke::default().with_color(self.outline).with_width(1.5),
            );
        }

        // Knob
        let knob_r = (h - 6.0) * 0.5;
        let cx = if self.checked { w - r } else { r };
        let knob_path = Path::circle(Point::new(cx, r), knob_r);
        frame.fill(&knob_path, self.knob);

        vec![frame.into_geometry()]
    }
}

/// Material 3 Expressive switch with checkmark/X glyph inside the knob (`StyledSwitch.qml`).
pub fn m3_switch<'a, M: Clone + 'a>(
    theme: &UiTheme,
    checked: bool,
    on_toggle: Option<M>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let h = (theme.body_size_px() + theme.tokens.padding_small * 2.0).round();
    let w = (h * 1.7).round();
    let track = if checked {
        theme.primary()
    } else {
        theme.surface_container_highest()
    };
    let knob = if checked {
        theme.on_primary()
    } else {
        theme.outline()
    };
    let glyph_color = if checked {
        theme.primary()
    } else {
        theme.surface_container_highest()
    };
    let glyph = if checked { "check" } else { "close" };
    let icon_sz = (h * 0.48).round();

    let bg: Element<'a, M, iced_core::Theme, Renderer> = Canvas::new(SwitchCanvas {
        checked,
        track,
        knob,
        outline: theme.outline(),
        show_outline: !checked,
    })
    .width(Length::Fixed(w))
    .height(Length::Fixed(h))
    .into();

    let knob_icon = container(material_icon(theme, glyph, icon_sz, glyph_color))
        .width(Length::Fixed(h))
        .height(Length::Fixed(h))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center);

    let icon_layer: Element<'a, M, iced_core::Theme, Renderer> = if checked {
        row![Space::new().width(Length::Fill), knob_icon]
            .width(Length::Fixed(w))
            .into()
    } else {
        row![knob_icon, Space::new().width(Length::Fill)]
            .width(Length::Fixed(w))
            .into()
    };

    let mut ma = mouse_area(stack![bg, icon_layer]);
    if let Some(msg) = on_toggle {
        ma = ma.on_press(msg);
    }
    ma.into()
}

struct SliderCanvas {
    fraction: f32,
    fg: Color,
    bg: Color,
}

impl<M> canvas::Program<M, iced_core::Theme, Renderer> for SliderCanvas {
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
        let w = bounds.width;
        let h = bounds.height;
        let track_h = 12.0_f32.min(h);
        let track_y = (h - track_h) * 0.5;
        let handle_w = 4.0;
        let gap = 4.0;
        let frac = self.fraction.clamp(0.0, 1.0);
        let handle_x = (w - handle_w) * frac;

        // Active segment
        let active_w = (handle_x - gap).max(0.0);
        if active_w > 2.0 {
            let p = rounded_rect_path(
                Point::new(0.0, track_y),
                Size::new(active_w, track_h),
                track_h * 0.5,
            );
            frame.fill(&p, self.fg);
        }

        // Remaining segment
        let rem_x = handle_x + handle_w + gap;
        let rem_w = (w - rem_x).max(0.0);
        if rem_w > 2.0 {
            let p = rounded_rect_path(
                Point::new(rem_x, track_y),
                Size::new(rem_w, track_h),
                track_h * 0.5,
            );
            frame.fill(&p, self.bg);
            // End-stop dot
            frame.fill(
                &Path::circle(Point::new(w - track_h * 0.5, h * 0.5), 2.0),
                self.fg,
            );
        }

        // Tall vertical bar handle
        let handle_path = rounded_rect_path(
            Point::new(handle_x, 0.0),
            Size::new(handle_w, h),
            handle_w * 0.5,
        );
        frame.fill(&handle_path, self.fg);

        vec![frame.into_geometry()]
    }
}

/// Material 3 Expressive slider with vertical bar handle, track gap, and end dot (`StyledSlider.qml`).
pub fn m3_slider<'a, M: Clone + 'a>(
    theme: &UiTheme,
    range: std::ops::RangeInclusive<f32>,
    value: f32,
    on_change: impl Fn(f32) -> M + 'a,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let start = *range.start();
    let end = *range.end();
    let span = (end - start).abs().max(f32::EPSILON);
    let frac = ((value - start) / span).clamp(0.0, 1.0);

    let fg = theme.primary();
    let bg = theme.secondary_container();
    let visual = Canvas::new(SliderCanvas {
        fraction: frac,
        fg,
        bg,
    })
    .width(Length::Fill)
    .height(Length::Fixed(24.0));

    let hit = slider(range, value, on_change)
        .height(24.0)
        .style(|_t, _s| slider::Style {
            rail: slider::Rail {
                backgrounds: (Color::TRANSPARENT.into(), Color::TRANSPARENT.into()),
                width: 0.0,
                border: Border::default(),
            },
            handle: slider::Handle {
                shape: slider::HandleShape::Circle { radius: 0.0 },
                background: Color::TRANSPARENT.into(),
                border_width: 0.0,
                border_color: Color::TRANSPARENT,
            },
        });

    stack![visual, hit].width(Length::Fill).into()
}

/// Vertical Material 3 filled slider with circular icon handle + shadow (`FilledSlider.qml`).
pub fn filled_slider<'a, M: Clone + 'a>(
    theme: &UiTheme,
    icon_glyph: &'a str,
    range: std::ops::RangeInclusive<f32>,
    value: f32,
    height_px: f32,
    on_change: impl Fn(f32) -> M + 'a,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let start = *range.start();
    let end = *range.end();
    let span = (end - start).abs().max(f32::EPSILON);
    let frac = ((value - start) / span).clamp(0.0, 1.0);

    let track_w = 34.0_f32;
    let thumb_d = 34.0_f32;
    let fill_h = (height_px * frac).max(thumb_d);
    let bottom_offset = (fill_h - thumb_d).max(0.0);

    let track_bg = theme.surface_container_highest();
    let primary = theme.primary();
    let thumb_bg = theme.on_primary_container();
    let thumb_fg = theme.surface();
    let full_r = theme.tokens.rounding_full;
    let shadow = m3_shadow(theme, 2);

    let track = container(
        column![
            Space::new().height(Length::Fill),
            container(Space::new().width(track_w).height(fill_h)).style(move |_t| {
                container::Style {
                    background: Some(primary.into()),
                    border: Border {
                        radius: full_r.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }
            }),
        ]
        .width(Length::Fixed(track_w))
        .height(Length::Fixed(height_px)),
    )
    .style(move |_t| container::Style {
        background: Some(track_bg.into()),
        border: Border {
            radius: full_r.into(),
            ..Default::default()
        },
        ..Default::default()
    });

    let thumb = container(material_icon(theme, icon_glyph, 18.0, thumb_fg))
        .width(Length::Fixed(thumb_d))
        .height(Length::Fixed(thumb_d))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .style(move |_t| container::Style {
            background: Some(thumb_bg.into()),
            border: Border {
                radius: full_r.into(),
                ..Default::default()
            },
            shadow,
            ..Default::default()
        });

    let thumb_layer = column![
        Space::new().height(Length::Fill),
        thumb,
        Space::new().height(Length::Fixed(bottom_offset)),
    ]
    .width(Length::Fixed(track_w))
    .height(Length::Fixed(height_px))
    .align_x(Alignment::Center);

    let hit = vertical_slider(range, value, on_change)
        .width(track_w)
        .height(height_px)
        .style(|_t, _s| slider::Style {
            rail: slider::Rail {
                backgrounds: (Color::TRANSPARENT.into(), Color::TRANSPARENT.into()),
                width: 0.0,
                border: Border::default(),
            },
            handle: slider::Handle {
                shape: slider::HandleShape::Circle { radius: 0.0 },
                background: Color::TRANSPARENT.into(),
                border_width: 0.0,
                border_color: Color::TRANSPARENT,
            },
        });

    stack![track, thumb_layer, hit]
        .width(Length::Fixed(track_w))
        .height(Length::Fixed(height_px))
        .into()
}

/// Label + M3 Expressive slider row (`SliderRow.qml`).
pub fn slider_row<'a, M: Clone + 'a>(
    theme: &UiTheme,
    label: &'a str,
    value_label: &'a str,
    range: std::ops::RangeInclusive<f32>,
    value: f32,
    on_change: impl Fn(f32) -> M + 'a,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let surface = theme.surface_container();
    let radius = theme.tokens.rounding_medium;
    container(
        column![
            row![
                text(label)
                    .font(theme.sans_font())
                    .size(theme.body_size_px())
                    .color(theme.on_surface())
                    .width(Length::Fill),
                text(value_label)
                    .font(theme.sans_font())
                    .size(theme.small_size_px())
                    .color(theme.primary()),
            ]
            .align_y(Alignment::Center),
            m3_slider(theme, range, value, on_change),
        ]
        .spacing(theme.tokens.spacing_small),
    )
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

struct ProgressBarCanvas {
    fraction: f32,
    fg: Color,
    bg: Color,
}

impl<M> canvas::Program<M, iced_core::Theme, Renderer> for ProgressBarCanvas {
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
        let w = bounds.width;
        let h = bounds.height;
        let r = h * 0.5;
        let gap = 4.0;
        let frac = self.fraction.clamp(0.0, 1.0);
        let fill_w = (w * frac).max(0.0);

        if fill_w > 2.0 {
            frame.fill(
                &rounded_rect_path(Point::ORIGIN, Size::new(fill_w, h), r),
                self.fg,
            );
        }

        let rem_x = fill_w + gap;
        let rem_w = (w - rem_x).max(0.0);
        if rem_w > 2.0 {
            frame.fill(
                &rounded_rect_path(Point::new(rem_x, 0.0), Size::new(rem_w, h), r),
                self.bg,
            );
            frame.fill(&Path::circle(Point::new(w - r, r), 1.75), self.fg);
        }

        vec![frame.into_geometry()]
    }
}

/// Material 3 Expressive progress bar with gap and end-stop dot (`StyledProgressBar.qml`).
pub fn m3_progress_bar<'a, M: 'a>(
    theme: &UiTheme,
    fraction: f32,
    height_px: f32,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    Canvas::new(ProgressBarCanvas {
        fraction,
        fg: theme.primary(),
        bg: theme.secondary_container(),
    })
    .width(Length::Fill)
    .height(Length::Fixed(height_px.max(4.0)))
    .into()
}

/// Configuration for `circular_progress_styled` matching `CircularProgress.qml`.
#[derive(Debug, Clone, Copy)]
pub struct CircularProgressStyle {
    pub start_angle_deg: f32,
    pub sweep_angle_deg: f32,
    pub fg_color: Option<Color>,
    pub bg_color: Option<Color>,
    pub wavy: bool,
    pub wave_frequency: f32,
    pub wave_amplitude: f32,
    pub wave_phase: f32,
    pub has_end_indicator: bool,
}

impl Default for CircularProgressStyle {
    fn default() -> Self {
        Self {
            start_angle_deg: -90.0,
            sweep_angle_deg: 360.0,
            fg_color: None,
            bg_color: None,
            wavy: false,
            wave_frequency: 8.0,
            wave_amplitude: 0.5,
            wave_phase: 0.0,
            has_end_indicator: true,
        }
    }
}

struct CircularProgressCanvas {
    fraction: f32,
    stroke_w: f32,
    fg: Color,
    bg: Color,
    style: CircularProgressStyle,
}

impl<M> canvas::Program<M, iced_core::Theme, Renderer> for CircularProgressCanvas {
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
        let center = Point::new(bounds.width * 0.5, bounds.height * 0.5);
        let amp_mult = if self.style.wavy {
            self.style.wave_amplitude.max(0.0)
        } else {
            0.0
        };
        let radius = ((bounds.width.min(bounds.height) - self.stroke_w * (1.0 + amp_mult * 2.0))
            * 0.5)
            .max(2.0);
        let frac = self.fraction.clamp(0.003, 1.0);
        let start = self.style.start_angle_deg.to_radians();
        let total_sweep = self.style.sweep_angle_deg.clamp(1.0, 360.0).to_radians();
        let active_sweep = frac * total_sweep;
        let gap_rad = (self.stroke_w * 1.5 / radius).min(total_sweep * 0.15);

        if active_sweep > 0.03 {
            let active = if self.style.wavy && amp_mult > 0.0 {
                let amp_px = self.stroke_w * amp_mult;
                let steps = 72usize;
                let cycles = self.style.wave_frequency * (total_sweep / (2.0 * PI));
                Path::new(|b| {
                    for i in 0..=steps {
                        let u = i as f32 / steps as f32;
                        let angle = start + active_sweep * u;
                        let wave = (u * frac * cycles * 2.0 * PI + self.style.wave_phase).sin();
                        let r = radius + amp_px * wave;
                        let pt = Point::new(center.x + r * angle.cos(), center.y + r * angle.sin());
                        if i == 0 {
                            b.move_to(pt);
                        } else {
                            b.line_to(pt);
                        }
                    }
                })
            } else {
                Path::new(|b| {
                    b.arc(canvas::path::Arc {
                        center,
                        radius,
                        start_angle: iced_core::Radians(start),
                        end_angle: iced_core::Radians(start + active_sweep),
                    });
                })
            };
            frame.stroke(
                &active,
                Stroke::default()
                    .with_color(self.fg)
                    .with_width(self.stroke_w)
                    .with_line_cap(canvas::LineCap::Round),
            );
        }

        let end_gap = if self.style.sweep_angle_deg < 359.5 {
            0.0
        } else {
            gap_rad
        };
        let rem_start = start + active_sweep + gap_rad;
        let rem_end = start + total_sweep - end_gap;
        if rem_end > rem_start + 0.03 {
            let rem = Path::new(|b| {
                b.arc(canvas::path::Arc {
                    center,
                    radius,
                    start_angle: iced_core::Radians(rem_start),
                    end_angle: iced_core::Radians(rem_end),
                });
            });
            frame.stroke(
                &rem,
                Stroke::default()
                    .with_color(self.bg)
                    .with_width(self.stroke_w)
                    .with_line_cap(canvas::LineCap::Round),
            );
            if self.style.has_end_indicator {
                let dot = Point::new(
                    center.x + radius * rem_end.cos(),
                    center.y + radius * rem_end.sin(),
                );
                frame.fill(&Path::circle(dot, (self.stroke_w * 0.3).min(2.5)), self.fg);
            }
        }

        vec![frame.into_geometry()]
    }
}

/// Material 3 Expressive circular progress ring with wavy/sweep/color options (`CircularProgress.qml`).
pub fn circular_progress_styled<'a, M: 'a>(
    theme: &UiTheme,
    fraction: f32,
    size_px: f32,
    stroke_w: f32,
    style: CircularProgressStyle,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    Canvas::new(CircularProgressCanvas {
        fraction,
        stroke_w,
        fg: style.fg_color.unwrap_or_else(|| theme.primary()),
        bg: style
            .bg_color
            .unwrap_or_else(|| theme.secondary_container()),
        style,
    })
    .width(Length::Fixed(size_px))
    .height(Length::Fixed(size_px))
    .into()
}

/// Material 3 Expressive circular progress ring with gap and end dot (`CircularProgress.qml`).
pub fn circular_progress<'a, M: 'a>(
    theme: &UiTheme,
    fraction: f32,
    size_px: f32,
    stroke_w: f32,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    circular_progress_styled(
        theme,
        fraction,
        size_px,
        stroke_w,
        CircularProgressStyle::default(),
    )
}

/// Indeterminate rotating arc spinner (`CircularIndicator.qml`).
pub fn circular_indicator<'a, M: 'a>(
    theme: &UiTheme,
    phase_rad: f32,
    size_px: f32,
    stroke_w: f32,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    struct Spinner {
        phase_rad: f32,
        stroke_w: f32,
        fg: Color,
        bg: Color,
    }
    impl<M> canvas::Program<M, iced_core::Theme, Renderer> for Spinner {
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
            let center = Point::new(bounds.width * 0.5, bounds.height * 0.5);
            let radius = (bounds.width.min(bounds.height) - self.stroke_w) * 0.5;
            frame.stroke(
                &Path::circle(center, radius),
                Stroke::default()
                    .with_color(self.bg)
                    .with_width(self.stroke_w),
            );
            let arc = Path::new(|b| {
                b.arc(canvas::path::Arc {
                    center,
                    radius,
                    start_angle: iced_core::Radians(self.phase_rad),
                    end_angle: iced_core::Radians(self.phase_rad + PI * 1.15),
                });
            });
            frame.stroke(
                &arc,
                Stroke::default()
                    .with_color(self.fg)
                    .with_width(self.stroke_w)
                    .with_line_cap(canvas::LineCap::Round),
            );
            vec![frame.into_geometry()]
        }
    }

    Canvas::new(Spinner {
        phase_rad,
        stroke_w,
        fg: theme.primary(),
        bg: theme.secondary_container(),
    })
    .width(Length::Fixed(size_px))
    .height(Length::Fixed(size_px))
    .into()
}

/// Material 3 scalloped cookie loading indicator (`LoadingIndicator.qml`).
pub fn loading_indicator<'a, M: 'a>(
    theme: &UiTheme,
    size_px: f32,
    rotation_rad: f32,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    struct CookieShape {
        rotation_rad: f32,
        color: Color,
    }
    impl<M> canvas::Program<M, iced_core::Theme, Renderer> for CookieShape {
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
            let center = Point::new(bounds.width * 0.5, bounds.height * 0.5);
            let max_r = bounds.width.min(bounds.height) * 0.48;
            let lobes = 10.0_f32;
            let steps = 96usize;
            let path = Path::new(|b| {
                for i in 0..=steps {
                    let t = (i as f32 / steps as f32) * 2.0 * PI;
                    let r = max_r * (0.86 + 0.14 * (lobes * t).cos());
                    let angle = t + self.rotation_rad;
                    let pt = Point::new(center.x + r * angle.cos(), center.y + r * angle.sin());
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

    Canvas::new(CookieShape {
        rotation_rad,
        color: theme.primary(),
    })
    .width(Length::Fixed(size_px))
    .height(Length::Fixed(size_px))
    .into()
}

/// Numeric spin-box pairing an input with an `m3_slider` (`CustomSpinBox.qml`).
pub fn m3_spin_box<'a, M: Clone + 'a>(
    theme: &UiTheme,
    label: &'a str,
    text_val: &'a str,
    range: std::ops::RangeInclusive<f32>,
    slider_val: f32,
    on_text: impl Fn(String) -> M + 'a,
    on_slide: impl Fn(f32) -> M + 'a,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let surface = theme.surface_container();
    let radius = theme.tokens.rounding_medium;
    container(
        column![
            row![
                text(label)
                    .font(theme.sans_font())
                    .size(theme.body_size_px())
                    .color(theme.on_surface())
                    .width(Length::Fill),
                container(text_field_base(theme, "", text_val, on_text)).width(Length::Fixed(84.0)),
            ]
            .spacing(theme.tokens.spacing_small)
            .align_y(Alignment::Center),
            m3_slider(theme, range, slider_val, on_slide),
        ]
        .spacing(theme.tokens.spacing_small),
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

fn rounded_rect_path(origin: Point, size: Size, radius: f32) -> Path {
    let r = radius.min(size.width * 0.5).min(size.height * 0.5);
    let x = origin.x;
    let y = origin.y;
    let w = size.width;
    let h = size.height;
    Path::new(|b| {
        b.move_to(Point::new(x + r, y));
        b.line_to(Point::new(x + w - r, y));
        b.arc_to(Point::new(x + w, y), Point::new(x + w, y + r), r);
        b.line_to(Point::new(x + w, y + h - r));
        b.arc_to(Point::new(x + w, y + h), Point::new(x + w - r, y + h), r);
        b.line_to(Point::new(x + r, y + h));
        b.arc_to(Point::new(x, y + h), Point::new(x, y + h - r), r);
        b.line_to(Point::new(x, y + r));
        b.arc_to(Point::new(x, y), Point::new(x + r, y), r);
        b.close();
    })
}
