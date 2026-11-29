//! Image, animated image, media, video, and window preview components (`Wave 1` + `Wave 3`).

use std::path::Path;

use iced_core::{Alignment, Border, ContentFit, Element, Length};
use iced_wgpu::Renderer;
use iced_widget::{column, container, image as iced_image, text};

use crate::components::effects::colouriser;
use crate::components::primitives::material_icon;
use crate::theme::UiTheme;

const MAX_DECODE_DIM: u32 = 16_384;
const MAX_DECODE_BYTES: u64 = 128 * 1024 * 1024;

/// Cached raster image display (`CachingImage.qml`).
pub fn caching_image<'a, M: 'a>(
    path: &Path,
    width: Length,
    height: Length,
    fit: ContentFit,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    iced_image(iced_image::Handle::from_path(path))
        .width(width)
        .height(height)
        .content_fit(fit)
        .into()
}

/// Cached application/status icon display (`CachingIconImage.qml`).
pub fn caching_icon<'a, M: 'a>(
    path: &Path,
    size_px: f32,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    caching_image(
        path,
        Length::Fixed(size_px),
        Length::Fixed(size_px),
        ContentFit::Contain,
    )
}

/// Fade-ready raster image (`FadeImage.qml`, opacity controlled by `motion.rs`).
pub fn fade_image<'a, M: 'a>(
    path: &Path,
    width: Length,
    height: Length,
    opacity: f32,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    iced_image(iced_image::Handle::from_path(path))
        .width(width)
        .height(height)
        .content_fit(ContentFit::Cover)
        .opacity(opacity.clamp(0.0, 1.0))
        .into()
}

/// Frame-ticked animated image display (`CachingAnimatedImage.qml`), gated by `playing` & byte/dim caps.
pub fn animated_image<'a, M: 'a>(
    theme: &UiTheme,
    frame_rgba: Option<(u32, u32, Vec<u8>)>,
    fallback_path: Option<&Path>,
    width: Length,
    height: Length,
    playing: bool,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    if playing
        && let Some((w, h, bytes)) = frame_rgba
        && w > 0
        && h > 0
        && w <= MAX_DECODE_DIM
        && h <= MAX_DECODE_DIM
        && (bytes.len() as u64) <= MAX_DECODE_BYTES
    {
        return iced_image(iced_image::Handle::from_rgba(w, h, bytes))
            .width(width)
            .height(height)
            .content_fit(ContentFit::Cover)
            .into();
    }
    if let Some(p) = fallback_path
        && p.is_file()
    {
        return caching_image(p, width, height, ContentFit::Cover);
    }
    let surface_c = theme.surface_container();
    let rounding_m = theme.tokens.rounding_medium;
    container(material_icon(
        theme,
        "gif_box",
        theme.title_size_px() * 1.5,
        theme.on_surface_variant(),
    ))
    .width(width)
    .height(height)
    .center_x(Length::Fill)
    .center_y(Length::Fill)
    .style(move |_t| container::Style {
        background: Some(surface_c.into()),
        border: Border {
            radius: rounding_m.into(),
            ..Default::default()
        },
        ..Default::default()
    })
    .into()
}

/// Unified media dispatcher supporting static, animated, and tinted modes (`MediaView.qml`).
pub fn media_view<'a, M: 'a>(
    theme: &UiTheme,
    path: Option<&Path>,
    width: Length,
    height: Length,
    tint_strength: f32,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    let surface_c = theme.surface_container();
    let rounding_m = theme.tokens.rounding_medium;
    let base: Element<'a, M, iced_core::Theme, Renderer> = if let Some(p) = path
        && p.is_file()
    {
        caching_image(p, width, height, ContentFit::Cover)
    } else {
        container(material_icon(
            theme,
            "image",
            theme.title_size_px() * 1.5,
            theme.on_surface_variant(),
        ))
        .width(width)
        .height(height)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(move |_t| container::Style {
            background: Some(surface_c.into()),
            border: Border {
                radius: rounding_m.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
    };

    if tint_strength > 0.0 {
        colouriser(theme.primary(), tint_strength, rounding_m, base)
    } else {
        base
    }
}

/// Lazy video frame sink (`CachingVideo.qml` — zero eager FFmpeg/CUDA allocation when idle).
pub fn video_player<'a, M: 'a>(
    theme: &UiTheme,
    frame_rgba: Option<(u32, u32, Vec<u8>)>,
    width: Length,
    height: Length,
    visible: bool,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    if visible
        && let Some((w, h, bytes)) = frame_rgba
        && w > 0
        && h > 0
        && w <= MAX_DECODE_DIM
        && h <= MAX_DECODE_DIM
    {
        return iced_image(iced_image::Handle::from_rgba(w, h, bytes))
            .width(width)
            .height(height)
            .content_fit(ContentFit::Cover)
            .into();
    }
    let surface_c = theme.surface_container();
    let outline_v = theme.outline_variant();
    let rounding_m = theme.tokens.rounding_medium;
    container(
        column![
            material_icon(theme, "movie", theme.title_size_px() * 1.4, theme.primary()),
            text("Video Idle")
                .font(theme.sans_font())
                .size(theme.small_size_px())
                .color(theme.on_surface_variant()),
        ]
        .spacing(theme.tokens.spacing_extra_small)
        .align_x(Alignment::Center),
    )
    .width(width)
    .height(height)
    .center_x(Length::Fill)
    .center_y(Length::Fill)
    .style(move |_t| container::Style {
        background: Some(surface_c.into()),
        border: Border {
            color: outline_v,
            width: 1.0,
            radius: rounding_m.into(),
        },
        ..Default::default()
    })
    .into()
}

/// Lazy PipeWire window preview sink (`WindowPreview.qml`) with icon/title fallback.
pub fn window_preview<'a, M: 'a>(
    theme: &UiTheme,
    title: &'a str,
    frame_rgba: Option<(u32, u32, Vec<u8>)>,
    width: Length,
    height: Length,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    if let Some((w, h, bytes)) = frame_rgba
        && w > 0
        && h > 0
        && w <= MAX_DECODE_DIM
        && h <= MAX_DECODE_DIM
    {
        return iced_image(iced_image::Handle::from_rgba(w, h, bytes))
            .width(width)
            .height(height)
            .content_fit(ContentFit::Cover)
            .into();
    }
    let surface_c = theme.surface_container();
    let outline_v = theme.outline_variant();
    let rounding_m = theme.tokens.rounding_medium;
    container(
        column![
            material_icon(
                theme,
                "web_asset",
                theme.title_size_px() * 1.4,
                theme.primary()
            ),
            text(title)
                .font(theme.sans_font())
                .size(theme.small_size_px())
                .color(theme.on_surface()),
        ]
        .spacing(theme.tokens.spacing_extra_small)
        .align_x(Alignment::Center),
    )
    .width(width)
    .height(height)
    .center_x(Length::Fill)
    .center_y(Length::Fill)
    .style(move |_t| container::Style {
        background: Some(surface_c.into()),
        border: Border {
            color: outline_v,
            width: 1.0,
            radius: rounding_m.into(),
        },
        ..Default::default()
    })
    .into()
}
