//! Material 3 elevation, glows, borders, tinting, and alpha masks (`Wave 1` + `Wave 3`).

use iced_core::{Border, Color, Element, Length, Point, Rectangle, Shadow, Size, Vector};
use iced_wgpu::Renderer;
use iced_widget::canvas::{self, Canvas, Frame, Path, Stroke};
use iced_widget::{container, stack};

use crate::components::primitives::{clipping_rect, material_icon};
use crate::theme::UiTheme;

/// Returns a Material 3 [`Shadow`] for elevation `level` (`0..=5`, `Elevation.qml`).
#[must_use]
pub fn m3_shadow(theme: &UiTheme, level: u8) -> Shadow {
    if level == 0 {
        return Shadow::default();
    }
    let clamped = level.min(5) as f32;
    let mut color = theme.shadow_color();
    color.a = (0.14 + clamped * 0.03).min(0.35);
    Shadow {
        color,
        offset: Vector::new(0.0, clamped * 1.5),
        blur_radius: clamped * 4.0,
    }
}

/// Ambient radial glow backdrop behind a card (`AmbientGlow.qml`).
pub fn ambient_glow<'a, M: 'a>(
    theme: &UiTheme,
    glow_color: Color,
    intensity: f32,
    content: impl Into<Element<'a, M, iced_core::Theme, Renderer>>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    struct GlowCanvas {
        color: Color,
        intensity: f32,
    }
    impl<M> canvas::Program<M, iced_core::Theme, Renderer> for GlowCanvas {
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
            let max_r = bounds.width.max(bounds.height) * 0.6;
            let rings = 10usize;
            for i in (0..rings).rev() {
                let t = (i + 1) as f32 / rings as f32;
                let alpha = (1.0 - t).powf(1.6) * self.intensity.clamp(0.0, 1.0) * 0.32;
                if alpha > 0.002 {
                    frame.fill(
                        &Path::circle(c, max_r * t),
                        Color {
                            a: alpha,
                            ..self.color
                        },
                    );
                }
            }
            vec![frame.into_geometry()]
        }
    }

    let bg = Canvas::new(GlowCanvas {
        color: glow_color,
        intensity,
    })
    .width(Length::Fill)
    .height(Length::Fill);

    let radius = theme.tokens.rounding_large;
    let surface_c = theme.surface_container();
    let card = container(content).style(move |_t| container::Style {
        background: Some(surface_c.into()),
        border: Border {
            radius: radius.into(),
            ..Default::default()
        },
        ..Default::default()
    });
    stack![
        bg,
        container(card)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
    ]
    .into()
}

/// Inverted-cutout inner border frame (`InnerBorder.qml`).
pub fn inner_border<'a, M: 'a>(
    border_color: Color,
    thickness: f32,
    radius: f32,
    content: impl Into<Element<'a, M, iced_core::Theme, Renderer>>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    struct InnerBorderCanvas {
        color: Color,
        thickness: f32,
        radius: f32,
    }
    impl<M> canvas::Program<M, iced_core::Theme, Renderer> for InnerBorderCanvas {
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
            let pad = self.thickness * 0.5;
            let w = (bounds.width - self.thickness).max(1.0);
            let h = (bounds.height - self.thickness).max(1.0);
            let r = self.radius.min(w * 0.5).min(h * 0.5);
            let p = Path::new(|b| {
                b.move_to(Point::new(pad + r, pad));
                b.line_to(Point::new(pad + w - r, pad));
                b.arc_to(Point::new(pad + w, pad), Point::new(pad + w, pad + r), r);
                b.line_to(Point::new(pad + w, pad + h - r));
                b.arc_to(
                    Point::new(pad + w, pad + h),
                    Point::new(pad + w - r, pad + h),
                    r,
                );
                b.line_to(Point::new(pad + r, pad + h));
                b.arc_to(Point::new(pad, pad + h), Point::new(pad, pad + h - r), r);
                b.line_to(Point::new(pad, pad + r));
                b.arc_to(Point::new(pad, pad), Point::new(pad + r, pad), r);
                b.close();
            });
            frame.stroke(
                &p,
                Stroke::default()
                    .with_color(self.color)
                    .with_width(self.thickness),
            );
            vec![frame.into_geometry()]
        }
    }

    let overlay = Canvas::new(InnerBorderCanvas {
        color: border_color,
        thickness,
        radius,
    })
    .width(Length::Fill)
    .height(Length::Fill);

    stack![content.into(), overlay].into()
}

/// Tints child content with a colourisation overlay (`Colouriser.qml`).
pub fn colouriser<'a, M: 'a>(
    tint: Color,
    strength: f32,
    radius: f32,
    content: impl Into<Element<'a, M, iced_core::Theme, Renderer>>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let overlay_col = Color {
        a: strength.clamp(0.0, 1.0),
        ..tint
    };
    let overlay = container(
        iced_widget::Space::new()
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .style(move |_t| container::Style {
        background: Some(overlay_col.into()),
        border: Border {
            radius: radius.into(),
            ..Default::default()
        },
        ..Default::default()
    });
    stack![content.into(), overlay].into()
}

/// Colourised icon badge (`ColouredIcon.qml`).
pub fn coloured_icon<'a, M: 'a>(
    theme: &UiTheme,
    glyph: &'a str,
    size_px: f32,
    tint: Color,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let bg = Color { a: 0.16, ..tint };
    container(material_icon(theme, glyph, size_px, tint))
        .padding(theme.tokens.padding_small)
        .style(move |_t| container::Style {
            background: Some(bg.into()),
            border: Border {
                radius: Size::new(size_px, size_px).width.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}

/// Rounded alpha-mask wrapper (`Mask.qml`).
pub fn alpha_mask<'a, M: 'a>(
    theme: &UiTheme,
    radius: f32,
    content: impl Into<Element<'a, M, iced_core::Theme, Renderer>>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    clipping_rect(theme, content, theme.surface_container(), radius)
}
