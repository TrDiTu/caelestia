//! Scrollable containers and vertical-fade wrappers (`Wave 1` + `Wave 3`).

use iced_core::{Color, Element, Length, Point, Rectangle, Size};
use iced_wgpu::Renderer;
use iced_widget::canvas::{self, Canvas, Frame, Path};
use iced_widget::{Space, column, scrollable, stack};

use crate::components::menus::m3_scrollbar_style;
use crate::theme::UiTheme;

/// Theme-styled scrollable container (`StyledFlickable.qml`).
pub fn styled_scrollable<'a, M: 'a>(
    theme: &UiTheme,
    content: impl Into<Element<'a, M, iced_core::Theme, Renderer>>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let style = m3_scrollbar_style(theme);
    scrollable(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_t, _status| style)
        .into()
}

/// Theme-styled vertical list inside a [`styled_scrollable`] (`StyledListView.qml`).
pub fn styled_list<'a, M: 'a>(
    theme: &UiTheme,
    items: Vec<Element<'a, M, iced_core::Theme, Renderer>>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let list = column(items)
        .spacing(theme.tokens.spacing_small)
        .width(Length::Fill);
    styled_scrollable(theme, list)
}

struct VerticalFadeMask {
    surface: Color,
    fade_h: f32,
}

impl<M> canvas::Program<M, iced_core::Theme, Renderer> for VerticalFadeMask {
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
        let strips = 8usize;
        let fh = self.fade_h.min(bounds.height * 0.4);
        let sh = fh / strips as f32;
        for i in 0..strips {
            let alpha = 1.0 - (i as f32 + 0.5) / strips as f32;
            let c = Color {
                a: alpha * 0.85,
                ..self.surface
            };
            frame.fill(
                &Path::rectangle(
                    Point::new(0.0, i as f32 * sh),
                    Size::new(bounds.width, sh + 0.5),
                ),
                c,
            );
            frame.fill(
                &Path::rectangle(
                    Point::new(0.0, bounds.height - (i + 1) as f32 * sh),
                    Size::new(bounds.width, sh + 0.5),
                ),
                c,
            );
        }
        vec![frame.into_geometry()]
    }
}

/// Scrollable container with top/bottom vertical alpha-fade edges (`VerticalFadeFlickable.qml`).
pub fn fade_scrollable<'a, M: 'a>(
    theme: &UiTheme,
    fade_height_px: f32,
    content: impl Into<Element<'a, M, iced_core::Theme, Renderer>>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let base = styled_scrollable(theme, content);
    let mask = Canvas::new(VerticalFadeMask {
        surface: theme.surface(),
        fade_h: fade_height_px,
    })
    .width(Length::Fill)
    .height(Length::Fill);
    stack![base, mask, Space::new()].into()
}

/// Vertical list with top/bottom vertical alpha-fade edges (`VerticalFadeListView.qml`).
pub fn fade_list<'a, M: 'a>(
    theme: &UiTheme,
    fade_height_px: f32,
    items: Vec<Element<'a, M, iced_core::Theme, Renderer>>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let list = column(items)
        .spacing(theme.tokens.spacing_small)
        .width(Length::Fill);
    fade_scrollable(theme, fade_height_px, list)
}
