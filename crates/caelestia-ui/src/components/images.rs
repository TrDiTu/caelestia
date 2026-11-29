//! Image & icon display components (`Wave 1` — 3 components).

use std::path::Path;

use iced_core::{ContentFit, Element, Length};
use iced_wgpu::Renderer;
use iced_widget::image as iced_image;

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
