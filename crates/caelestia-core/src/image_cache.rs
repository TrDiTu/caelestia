//! SHA-256 keyed image thumbnail cache and dominant-color / luminance analyser.

use std::fs;
use std::path::{Path, PathBuf};

use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, ImageFormat};
use sha2::{Digest, Sha256};
use tempfile::NamedTempFile;

use crate::CoreError;

const MAX_IMAGE_FILE_BYTES: u64 = 128 * 1024 * 1024;
const MAX_IMAGE_DIM: u32 = 16_384;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FillMode {
    Crop,
    Fit,
    Stretch,
}

impl FillMode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Crop => "crop",
            Self::Fit => "fit",
            Self::Stretch => "stretch",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImageAnalysis {
    pub dominant_rgb: [u8; 3],
    pub luminance: f64,
}

pub struct ImageCache;

impl ImageCache {
    /// Computes deterministic SHA-256 cache file path inside `cache_dir`.
    #[must_use]
    pub fn cache_path_for(
        cache_dir: &Path,
        source_path: &Path,
        width: u32,
        height: u32,
        fill_mode: FillMode,
    ) -> PathBuf {
        let mut hasher = Sha256::new();
        hasher.update(source_path.to_string_lossy().as_bytes());
        hasher.update(b":");
        hasher.update(width.to_le_bytes());
        hasher.update(height.to_le_bytes());
        hasher.update(fill_mode.as_str().as_bytes());
        let key = hex::encode(hasher.finalize());
        cache_dir.join(format!("{key}.png"))
    }

    /// Generates the cached PNG atomically if missing, enforcing size and dimension bounds.
    pub fn ensure_cached(
        source_path: &Path,
        cache_path: &Path,
        width: u32,
        height: u32,
        fill_mode: FillMode,
    ) -> Result<PathBuf, CoreError> {
        if cache_path.exists() {
            return Ok(cache_path.to_path_buf());
        }
        if width == 0 || height == 0 || width > MAX_IMAGE_DIM || height > MAX_IMAGE_DIM {
            return Err(CoreError::InvalidInput(
                "target image dimensions out of bounds".into(),
            ));
        }

        let img = open_bounded_image(source_path)?;
        let resized = match fill_mode {
            FillMode::Crop => img.resize_to_fill(width, height, FilterType::Triangle),
            FillMode::Fit => img.resize(width, height, FilterType::Triangle),
            FillMode::Stretch => img.resize_exact(width, height, FilterType::Triangle),
        };

        let parent = cache_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .ok_or_else(|| CoreError::InvalidInput("invalid cache path".into()))?;
        fs::create_dir_all(parent)?;

        let tmp = NamedTempFile::new_in(parent)?;
        resized.save_with_format(tmp.path(), ImageFormat::Png)?;
        tmp.persist(cache_path)
            .map_err(|e| CoreError::Io(e.error))?;
        Ok(cache_path.to_path_buf())
    }
}

pub struct ImageAnalyser;

impl ImageAnalyser {
    /// Analyses an image file on disk for dominant RGB color and relative luminance (`0.0..=1.0`).
    pub fn analyse_path(source_path: &Path, rescale_size: u32) -> Result<ImageAnalysis, CoreError> {
        let img = open_bounded_image(source_path)?;
        Ok(Self::analyse_image(&img, rescale_size))
    }

    /// Computes average/dominant RGB and WCAG relative luminance on a downsampled image.
    #[must_use]
    pub fn analyse_image(img: &DynamicImage, rescale_size: u32) -> ImageAnalysis {
        let size = rescale_size.clamp(8, 256);
        let thumb = img.resize_exact(size, size, FilterType::Triangle);
        let mut r_sum: u64 = 0;
        let mut g_sum: u64 = 0;
        let mut b_sum: u64 = 0;
        let mut count: u64 = 0;

        for (_, _, px) in thumb.pixels() {
            let [r, g, b, a] = px.0;
            if a == 0 {
                continue;
            }
            r_sum += u64::from(r);
            g_sum += u64::from(g);
            b_sum += u64::from(b);
            count += 1;
        }

        if count == 0 {
            return ImageAnalysis {
                dominant_rgb: [0, 0, 0],
                luminance: 0.0,
            };
        }

        let r = (r_sum / count) as u8;
        let g = (g_sum / count) as u8;
        let b = (b_sum / count) as u8;
        let lum = (0.2126 * f64::from(r) + 0.7152 * f64::from(g) + 0.0722 * f64::from(b)) / 255.0;

        ImageAnalysis {
            dominant_rgb: [r, g, b],
            luminance: lum.clamp(0.0, 1.0),
        }
    }
}

fn open_bounded_image(source_path: &Path) -> Result<DynamicImage, CoreError> {
    let meta = fs::metadata(source_path)?;
    if meta.len() > MAX_IMAGE_FILE_BYTES {
        return Err(CoreError::InvalidInput(
            "image file exceeds 128 MiB limit".into(),
        ));
    }
    let (w, h) = image::image_dimensions(source_path)?;
    if w == 0 || h == 0 || w > MAX_IMAGE_DIM || h > MAX_IMAGE_DIM {
        return Err(CoreError::InvalidInput(
            "image dimensions exceed 16384px limit".into(),
        ));
    }
    Ok(image::open(source_path)?)
}
