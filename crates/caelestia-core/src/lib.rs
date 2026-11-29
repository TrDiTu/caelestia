//! Core desktop services: D-Bus, PipeWire, FFT, QuickShare, AppDB, and OCR.

pub mod appdb;
pub mod audio;
pub mod dbus;
pub mod image_cache;
pub mod ipc;
pub mod ocr;
pub mod quickshare;
pub mod services;
pub mod system;
pub mod telemetry;
pub mod utils;

use thiserror::Error;

pub const CRATE_NAME: &str = "caelestia-core";

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("D-Bus error: {0}")]
    DBus(#[from] zbus::Error),
    #[error("D-Bus fdo error: {0}")]
    DBusFdo(#[from] zbus::fdo::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("image error: {0}")]
    Image(#[from] image::ImageError),
    #[error("PipeWire error: {0}")]
    PipeWire(String),
    #[error("OCR error: {0}")]
    Ocr(String),
    #[error("crypto error: {0}")]
    Crypto(String),
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("security violation: {0}")]
    Security(String),
    #[error("timeout: {0}")]
    Timeout(String),
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("missing environment variable: {0}")]
    MissingEnv(&'static str),
}

#[cfg(test)]
mod tests {
    use crate::audio::SpectrumAnalyzer;
    use crate::dbus::notifications::{NotifData, NotificationStore};
    use crate::telemetry::{format_bytes, format_duration, format_temp};

    #[test]
    fn notification_store_evicts_oldest_when_full() {
        let mut store = NotificationStore::new(2);
        let mk = |summary: &str| NotifData {
            id: 0,
            app_name: "test".into(),
            app_icon: String::new(),
            summary: summary.into(),
            body: String::new(),
            urgency: 1,
            transient: false,
            actions: Vec::new(),
        };
        let id1 = store.push(0, mk("one"));
        let _id2 = store.push(0, mk("two"));
        let id3 = store.push(0, mk("three"));
        assert_eq!(store.len(), 2);
        assert!(!store.dismiss(id1));
        assert!(store.dismiss(id3));
    }

    #[test]
    fn spectrum_analyzer_detects_sine_energy() {
        let mut analyzer = SpectrumAnalyzer::new(256, 16);
        let samples: Vec<f32> = (0..256).map(|i| (i as f32 * 0.2).sin()).collect();
        let mut bars = Vec::new();
        let _beat = analyzer.process(&samples, &mut bars);
        assert_eq!(bars.len(), 16);
        assert!(bars.iter().copied().fold(0.0f32, f32::max) > 0.0);
    }

    #[test]
    fn unit_formatters_work() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1024 * 1024), "1.0 MiB");
        assert_eq!(format_temp(25.0, false), "25°C");
        assert_eq!(format_temp(0.0, true), "32°F");
        assert_eq!(format_duration(65), "01:05");
    }
}
