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

enum SvgTok {
    Cmd(char),
    Num(f32),
}

fn tokenize_svg_path(d: &str) -> Vec<SvgTok> {
    let mut out = Vec::new();
    let bytes = d.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() || b == b',' {
            i += 1;
            continue;
        }
        if b.is_ascii_alphabetic() {
            out.push(SvgTok::Cmd(b as char));
            i += 1;
            continue;
        }
        let start = i;
        let mut seen_dot = false;
        if b == b'-' || b == b'+' {
            i += 1;
        }
        while i < bytes.len() {
            let c = bytes[i];
            if c.is_ascii_digit() {
                i += 1;
            } else if c == b'.' && !seen_dot {
                seen_dot = true;
                i += 1;
            } else {
                break;
            }
        }
        if let Ok(s) = std::str::from_utf8(&bytes[start..i])
            && let Ok(val) = s.parse::<f32>()
        {
            out.push(SvgTok::Num(val));
        }
    }
    out
}

fn build_svg_path(d: &str, map: impl Fn(f32, f32) -> Point) -> Path {
    let toks = tokenize_svg_path(d);
    Path::new(|b| {
        let mut ti = 0;
        let mut cmd = ' ';
        let mut cur = (0.0_f32, 0.0_f32);
        let mut sub_start = (0.0_f32, 0.0_f32);

        let next_num = |ti: &mut usize| -> Option<f32> {
            match toks.get(*ti) {
                Some(SvgTok::Num(v)) => {
                    *ti += 1;
                    Some(*v)
                }
                _ => None,
            }
        };

        while ti < toks.len() {
            if let Some(SvgTok::Cmd(c)) = toks.get(ti) {
                cmd = *c;
                ti += 1;
                if cmd == 'Z' || cmd == 'z' {
                    b.close();
                    cur = sub_start;
                    continue;
                }
            }
            match cmd {
                'M' | 'm' => {
                    if let (Some(x), Some(y)) = (next_num(&mut ti), next_num(&mut ti)) {
                        let nx = if cmd == 'm' { cur.0 + x } else { x };
                        let ny = if cmd == 'm' { cur.1 + y } else { y };
                        cur = (nx, ny);
                        sub_start = cur;
                        b.move_to(map(nx, ny));
                        cmd = if cmd == 'm' { 'l' } else { 'L' };
                    } else {
                        break;
                    }
                }
                'L' | 'l' => {
                    if let (Some(x), Some(y)) = (next_num(&mut ti), next_num(&mut ti)) {
                        let nx = if cmd == 'l' { cur.0 + x } else { x };
                        let ny = if cmd == 'l' { cur.1 + y } else { y };
                        cur = (nx, ny);
                        b.line_to(map(nx, ny));
                    } else {
                        break;
                    }
                }
                'H' | 'h' => {
                    if let Some(x) = next_num(&mut ti) {
                        let nx = if cmd == 'h' { cur.0 + x } else { x };
                        cur.0 = nx;
                        b.line_to(map(cur.0, cur.1));
                    } else {
                        break;
                    }
                }
                'V' | 'v' => {
                    if let Some(y) = next_num(&mut ti) {
                        let ny = if cmd == 'v' { cur.1 + y } else { y };
                        cur.1 = ny;
                        b.line_to(map(cur.0, cur.1));
                    } else {
                        break;
                    }
                }
                'C' | 'c' => {
                    if let (Some(x1), Some(y1), Some(x2), Some(y2), Some(x), Some(y)) = (
                        next_num(&mut ti),
                        next_num(&mut ti),
                        next_num(&mut ti),
                        next_num(&mut ti),
                        next_num(&mut ti),
                        next_num(&mut ti),
                    ) {
                        let rel = cmd == 'c';
                        let c1 = if rel {
                            (cur.0 + x1, cur.1 + y1)
                        } else {
                            (x1, y1)
                        };
                        let c2 = if rel {
                            (cur.0 + x2, cur.1 + y2)
                        } else {
                            (x2, y2)
                        };
                        let end = if rel { (cur.0 + x, cur.1 + y) } else { (x, y) };
                        cur = end;
                        b.bezier_curve_to(map(c1.0, c1.1), map(c2.0, c2.1), map(end.0, end.1));
                    } else {
                        break;
                    }
                }
                _ => {
                    ti += 1;
                }
            }
        }
    })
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
        surface: Color,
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
            const DESIGN_W: f32 = 128.0;
            const TOTAL_H: f32 = 112.0;
            let mut frame = Frame::new(renderer, bounds.size());
            let s = (bounds.width / DESIGN_W).min(bounds.height / TOTAL_H);
            let ox = (bounds.width - DESIGN_W * s) * 0.5;
            let oy = (bounds.height - TOTAL_H * s) * 0.5;
            let p = |x: f32, y: f32| Point::new(ox + x * s, oy + y * s);

            // Top crescent (`Logo.qml` lines 44)
            let top_svg = "m42.56,42.96c-7.76,1.6-16.36,4.22-22.44,6.22-.49.16-.88-.44-.53-.82,5.37-5.85,9.66-13.3,9.66-13.3,8.66-14.67,22.97-23.51,39.85-21.14,6.47.91,12.33,3.38,17.26,6.98.99.72,1.14,2.14.31,3.04-.4.44-.95.67-1.51.67-.34,0-.69-.09-1-.26-3.21-1.84-6.82-2.69-10.71-3.24-13.1-1.84-25.41,4.75-31.06,15.83-.94,1.84-.61,3.81.45,5.21.22.3.07.72-.29.8Z";
            frame.fill(&build_svg_path(top_svg, p), self.primary);

            // Bottom swoop (`Logo.qml` line 53)
            let bottom_svg = "m103.02,51.8c-.65.11-1.26-.37-1.28-1.03-.06-1.96.15-3.89-.2-5.78-.28-1.48-1.66-2.5-3.16-2.34h-.05c-6.53.73-24.63,3.1-48,9.32-6.89,1.83-9.83,10-5.67,15.79,4.62,6.44,11.84,10.93,20.41,12.13,11.82,1.66,22.99-3.36,29.21-12.65.54-.81,1.54-1.17,2.47-.86.91.3,1.47,1.15,1.47,2.04,0,.33-.08.66-.24.98-7.23,14.21-22.91,22.95-39.59,20.6-7.84-1.1-14.8-4.5-20.28-9.43,0,0,0,0-.02-.01-7.28-5.14-14.7-9.99-27.24-11.98-18.82-2.98-9.53-8.75.46-13.78,7.36-3.13,25.17-7.9,36.24-10.73.16-.03.31-.06.47-.1,1.52-.4,3.2-.83,5.02-1.29,1.06-.26,1.93-.48,2.58-.64.09-.02.18-.04.26-.06.31-.08.56-.14.73-.18.03,0,.06-.01.08-.02.03,0,.05-.01.07-.02.02,0,.04,0,.06-.01.01,0,.03,0,.04-.01,0,0,.02,0,.03,0,.01,0,.02,0,.02,0,10.62-2.58,24.63-5.62,37.74-7.34,1.02-.13,2.03-.26,3.03-.37,7.49-.87,14.58-1.26,20.42-.81,25.43,1.95-4.71,16.77-15.12,18.61Z";
            frame.fill(&build_svg_path(bottom_svg, p), self.on_surface);

            // Three 4-point sparkles (`Logo.qml` lines 62, 71, 80)
            for star_svg in [
                "m98.12.06c-.29,2.08-1.72,8.42-8.36,9.19-.09,0-.09.13,0,.14,6.64.78,8.07,7.11,8.36,9.19.01.08.13.08.14,0,.29-2.08,1.72-8.42,8.36-9.19.09,0,.09-.13,0-.14-6.64-.78-8.07-7.11-8.36-9.19-.01-.08-.13-.08-.14,0Z",
                "m113.36,15.5c-.22,1.29-1.08,4.35-4.38,4.87-.08.01-.08.13,0,.14,3.3.52,4.17,3.58,4.38,4.87.01.08.13.08.14,0,.22-1.29,1.08-4.35,4.38-4.87.08-.01.08-.13,0-.14-3.3-.52-4.17-3.58-4.38-4.87-.01-.08-.13-.08-.14,0Z",
                "m112.69,65.22c-.19,1.01-.86,3.15-3.2,3.57-.08.01-.08.13,0,.14,2.34.42,3.01,2.56,3.2,3.57.01.08.13.08.14,0,.19-1.01.86-3.15,3.2-3.57.08-.01.08-.13,0-.14-2.34-.42-3.01-2.56-3.2-3.57-.01-.08-.13-.08-.14,0Z",
            ] {
                frame.fill(&build_svg_path(star_svg, p), self.primary);
            }

            // KDE badge circle (`badgeGroup` at x:77.08, y:65.23, 41x41, scale:1.2423)
            const BADGE_CX: f32 = 77.08 + 20.5;
            const BADGE_CY: f32 = 65.23 + 20.5;
            const BADGE_SCALE: f32 = 1.2423;
            let badge_center = p(BADGE_CX, BADGE_CY);
            let badge_r = 20.5 * BADGE_SCALE * s;
            let badge_circle = Path::circle(badge_center, badge_r);
            frame.fill(&badge_circle, self.primary);
            frame.stroke(
                &badge_circle,
                canvas::Stroke::default()
                    .with_color(self.surface)
                    .with_width((0.8 * BADGE_SCALE * s).max(0.8)),
            );

            // KDE gear + K glyph (`badgeGearGroup` x:-1.3667, y:-1.3667, scale:0.683333)
            let p_gear = |gx: f32, gy: f32| {
                let bx = -1.3667 + gx * 0.683_333;
                let by = -1.3667 + gy * 0.683_333;
                let lx = BADGE_CX + (bx - 20.5) * BADGE_SCALE;
                let ly = BADGE_CY + (by - 20.5) * BADGE_SCALE;
                p(lx, ly)
            };
            let gear_k_svg = "m 36,11.00001 -8,1.210938 v 28.9375 L 36,39.00001 V 27.820322 l 8,13.179688 8,-3 -10,-12 L 52.003906,13.003916 44.242188,11.00001 36,24.117198 Z m -16.289062,7.847656 c -0.189184,0 -0.378371,0.07368 -0.523438,0.21875 l -3.144531,3.144532 c -0.290135,0.290134 -0.220288,0.704614 0,1.05078 l 3.253906,5.109376 c -0.241085,0.500442 -0.449846,1.01582 -0.625,1.542968 -0.0077,0.02268 -0.01978,0.04368 -0.02734,0.0664 l -5.902344,1.3125 C 12.341647,31.381998 12,31.624856 12,32.035166 v 1.964844 1.964844 c 0,0.41031 0.341647,0.65318 0.742188,0.742188 l 5.902343,1.3125 c 0.01292,0.0388 0.03357,0.07462 0.04687,0.11328 0.17049,0.512084 0.372704,1.013054 0.605469,1.5 l -3.253906,5.10547 c -0.220288,0.346166 -0.290135,0.760646 0,1.05078 l 3.144532,3.144532 c 0.290135,0.290134 0.756735,0.290134 1.046876,0 l 5.101562,-3.25 c 0.501518,0.243898 1.01821,0.455272 1.546874,0.632812 0.0347,0.0122 0.06678,0.03108 0.10156,0.04296 l 1.308592,5.898436 C 28.29296,52.668124 28.62484,53 29.035148,53 h 4.441406 c 0.41031,0 0.65318,-0.341648 0.742188,-0.742188 l 1.308594,-6.078124 c 0.601208,-0.226026 1.184836,-0.496298 1.746094,-0.808594 l 4.980468,3.5625 c 0.290136,0.290134 0.756742,0.290134 1.046876,0 l 3.14453,-3.144532 c 0.290136,-0.290134 0.220288,-0.704614 0,-1.05078 l -1.89453,-2.875 -0.19922,0.07422 c -0.450502,0.16922 -0.95765,-0.0064 -1.20703,-0.417968 l -1.99218,-3.281242 C 39.492472,42.208682 35.572478,45.00001 31,45.00001 c -6.075132,0 -11,-4.924868 -11,-11 0,-4.66184 2.905598,-8.6367 7,-10.238282 v -2.191406 l -0.0156,0.07032 c -0.04416,0.015 -0.0849,0.03914 -0.1289,0.05468 -0.52165,0.17324 -1.03179,0.379376 -1.527344,0.617188 l -5.09378,-3.246094 c -0.145072,-0.145067 -0.334254,-0.21875 -0.523438,-0.21875 z";
            frame.fill(&build_svg_path(gear_k_svg, p_gear), self.on_primary);

            vec![frame.into_geometry()]
        }
    }

    Canvas::new(LogoCanvas {
        primary: theme.primary(),
        on_surface: theme.on_surface(),
        on_primary: theme.on_primary(),
        surface: theme.surface(),
    })
    .width(Length::Fixed(size_px * (128.0 / 112.0)))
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
