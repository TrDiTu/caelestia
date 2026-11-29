//! Core Material 3 surface, text, icon, and header primitives (`Wave 1`).

use std::f32::consts::PI;

use iced_core::text::Shaping;
use iced_core::{Border, Color, Element, Length, Padding, Point, Rectangle};
use iced_wgpu::Renderer;
use iced_widget::canvas::{self, Canvas, Fill, Frame, Path};
use iced_widget::{button, column, container, stack, text};

use crate::theme::UiTheme;

struct RoundedCornerMask {
    mask_color: Color,
    radius: f32,
}

impl<M> canvas::Program<M, iced_core::Theme, Renderer> for RoundedCornerMask {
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
        let r = self.radius.min(w * 0.5).min(h * 0.5);
        // Draw 4 corner spandrels so child corners are cleanly clipped to `radius`
        let corners = [
            (
                Point::ORIGIN,
                Point::new(r, 0.0),
                Point::new(0.0, r),
                Point::new(r, r),
            ),
            (
                Point::new(w, 0.0),
                Point::new(w - r, 0.0),
                Point::new(w, r),
                Point::new(w - r, r),
            ),
            (
                Point::new(w, h),
                Point::new(w - r, h),
                Point::new(w, h - r),
                Point::new(w - r, h - r),
            ),
            (
                Point::new(0.0, h),
                Point::new(r, h),
                Point::new(0.0, h - r),
                Point::new(r, h - r),
            ),
        ];
        for (corner, p1, p2, center) in corners {
            let spandrel = Path::new(|b| {
                b.move_to(corner);
                b.line_to(p1);
                let steps = 16usize;
                let a1 = (p1.y - center.y).atan2(p1.x - center.x);
                let mut a2 = (p2.y - center.y).atan2(p2.x - center.x);
                let mut diff = a2 - a1;
                if diff > PI {
                    diff -= 2.0 * PI;
                } else if diff < -PI {
                    diff += 2.0 * PI;
                }
                a2 = a1 + diff;
                for i in 1..=steps {
                    let t = i as f32 / steps as f32;
                    let ang = a1 + (a2 - a1) * t;
                    b.line_to(Point::new(
                        center.x + r * ang.cos(),
                        center.y + r * ang.sin(),
                    ));
                }
                b.close();
            });
            frame.fill(&spandrel, Fill::from(self.mask_color));
        }
        vec![frame.into_geometry()]
    }
}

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
    let base = container(content)
        .clip(true)
        .style(move |_t| container::Style {
            background: Some(background.into()),
            text_color: Some(on_surface),
            border: Border {
                radius: radius.into(),
                ..Default::default()
            },
            ..Default::default()
        });
    let mask = Canvas::new(RoundedCornerMask {
        mask_color: theme.surface(),
        radius,
    })
    .width(Length::Fill)
    .height(Length::Fill);
    stack![base, mask].into()
}

/// Caelestia + KDE vector brand logo (`Logo.qml`).
pub fn caelestia_logo<'a, M: 'a>(
    theme: &UiTheme,
    size_px: f32,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    struct LogoCanvas {
        primary: Color,
        on_surface: Color,
        on_primary: Color,
    }
    impl<M> canvas::Program<M, iced_core::Theme, Renderer> for LogoCanvas {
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
            let s = bounds.width.min(bounds.height) / 100.0;
            let p = |x: f32, y: f32| Point::new(x * s, y * s);

            // Top crescent arc
            let crescent = Path::new(|b| {
                b.move_to(p(22.0, 44.0));
                b.bezier_curve_to(p(28.0, 22.0), p(56.0, 14.0), p(68.0, 26.0));
                b.bezier_curve_to(p(54.0, 24.0), p(38.0, 30.0), p(36.0, 40.0));
                b.close();
            });
            frame.fill(&crescent, self.primary);

            // Main swoop ring
            let swoop = Path::new(|b| {
                b.move_to(p(12.0, 56.0));
                b.bezier_curve_to(p(20.0, 38.0), p(74.0, 26.0), p(88.0, 36.0));
                b.bezier_curve_to(p(90.0, 44.0), p(72.0, 48.0), p(66.0, 44.0));
                b.bezier_curve_to(p(44.0, 44.0), p(28.0, 54.0), p(26.0, 62.0));
                b.bezier_curve_to(p(32.0, 74.0), p(52.0, 78.0), p(62.0, 72.0));
                b.line_to(p(60.0, 82.0));
                b.bezier_curve_to(p(36.0, 86.0), p(12.0, 74.0), p(12.0, 56.0));
                b.close();
            });
            frame.fill(&swoop, self.on_surface);

            // Two 4-point sparkles
            for (cx, cy, r) in [(74.0, 16.0, 6.0), (83.0, 25.0, 4.0)] {
                let star = Path::new(|b| {
                    b.move_to(p(cx, cy - r));
                    b.quadratic_curve_to(p(cx, cy), p(cx + r, cy));
                    b.quadratic_curve_to(p(cx, cy), p(cx, cy + r));
                    b.quadratic_curve_to(p(cx, cy), p(cx - r, cy));
                    b.quadratic_curve_to(p(cx, cy), p(cx, cy - r));
                    b.close();
                });
                frame.fill(&star, self.primary);
            }

            // KDE badge circle + K glyph
            let badge_c = p(74.0, 74.0);
            frame.fill(&Path::circle(badge_c, 18.0 * s), self.primary);
            let k_path = Path::new(|b| {
                b.move_to(p(70.0, 64.0));
                b.line_to(p(74.0, 64.0));
                b.line_to(p(74.0, 73.0));
                b.line_to(p(81.0, 64.0));
                b.line_to(p(86.0, 64.0));
                b.line_to(p(78.0, 74.0));
                b.line_to(p(86.0, 84.0));
                b.line_to(p(81.0, 84.0));
                b.line_to(p(74.0, 75.0));
                b.line_to(p(74.0, 84.0));
                b.line_to(p(70.0, 84.0));
                b.close();
            });
            frame.fill(&k_path, self.on_primary);

            vec![frame.into_geometry()]
        }
    }

    Canvas::new(LogoCanvas {
        primary: theme.primary(),
        on_surface: theme.on_surface(),
        on_primary: theme.on_primary(),
    })
    .width(Length::Fixed(size_px))
    .height(Length::Fixed(size_px))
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
