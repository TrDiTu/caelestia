//! System, display, disk, recorder, audio-preset, and web-search services.

pub mod disks;
pub mod displays;
pub mod easyeffects;
pub mod recorder;
pub mod websearch;

pub use disks::{DiskInfo, DiskMonitor};
pub use displays::{DisplayManager, DisplayMode, DisplayOutput};
pub use easyeffects::EasyEffectsClient;
pub use recorder::{RecorderSnapshot, RecorderState};
pub use websearch::WebSearchConfig;
