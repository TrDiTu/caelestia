//! Lazy-loaded `ocrs` OCR engine wrapper (zero idle model memory until first use).

use std::path::{Path, PathBuf};

use ocrs::{ImageSource, OcrEngineParams};

use crate::CoreError;

#[derive(Default)]
pub struct OcrEngine {
    inner: Option<ocrs::OcrEngine>,
}

impl OcrEngine {
    #[must_use]
    pub const fn new() -> Self {
        Self { inner: None }
    }

    #[must_use]
    pub fn is_loaded(&self) -> bool {
        self.inner.is_some()
    }

    /// Default model paths under `~/.local/share/caelestia/ocrs/`.
    #[must_use]
    pub fn default_model_paths() -> Option<(PathBuf, PathBuf)> {
        let dir = dirs::data_local_dir()?.join("caelestia/ocrs");
        Some((
            dir.join("text-detection.rten"),
            dir.join("text-recognition.rten"),
        ))
    }

    /// Loads detection and recognition `.rten` models on demand.
    pub fn load(
        &mut self,
        detection_model: &Path,
        recognition_model: &Path,
    ) -> Result<(), CoreError> {
        let det = rten::Model::load_file(detection_model)
            .map_err(|e| CoreError::Ocr(format!("detection model load failed: {e}")))?;
        let rec = rten::Model::load_file(recognition_model)
            .map_err(|e| CoreError::Ocr(format!("recognition model load failed: {e}")))?;
        let engine = ocrs::OcrEngine::new(OcrEngineParams {
            detection_model: Some(det),
            recognition_model: Some(rec),
            ..Default::default()
        })
        .map_err(|e| CoreError::Ocr(format!("ocrs engine init failed: {e}")))?;
        self.inner = Some(engine);
        Ok(())
    }

    /// Drops loaded `rten` weights to reclaim RAM when OCR is idle.
    pub fn unload(&mut self) {
        self.inner = None;
    }

    /// Validates RGBA buffer dimensions and runs OCR if models are loaded.
    pub fn recognize_rgba(
        &self,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<String, CoreError> {
        let expected = (width as usize)
            .checked_mul(height as usize)
            .and_then(|px| px.checked_mul(4))
            .ok_or_else(|| CoreError::InvalidInput("RGBA buffer dimensions overflow".into()))?;
        if rgba.len() != expected {
            return Err(CoreError::InvalidInput(format!(
                "RGBA length {} does not match {}x{}x4 ({expected})",
                rgba.len(),
                width,
                height
            )));
        }

        let engine = self
            .inner
            .as_ref()
            .ok_or_else(|| CoreError::Ocr("OCR models not loaded".into()))?;

        let source = ImageSource::from_bytes(rgba, (width, height))
            .map_err(|e| CoreError::Ocr(format!("invalid RGBA image source: {e}")))?;
        let input = engine
            .prepare_input(source)
            .map_err(|e| CoreError::Ocr(format!("prepare_input failed: {e}")))?;
        let text = engine
            .get_text(&input)
            .map_err(|e| CoreError::Ocr(format!("get_text failed: {e}")))?;
        Ok(text)
    }
}
