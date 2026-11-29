//! PipeWire audio graph worker and `rustfft` CAVA spectrum analyzer.

pub mod cava;
pub mod pipewire_worker;

pub use cava::SpectrumAnalyzer;
pub use pipewire_worker::{AudioNode, PipeWireWorker};
