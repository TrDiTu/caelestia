//! `rustfft`-based audio spectrum analyzer and beat energy tracker (replaces `libcava`/`aubio`).

use std::sync::Arc;

use rustfft::num_complex::Complex;
use rustfft::{Fft, FftPlanner};

/// Reusable FFT spectrum analyzer producing normalized `[0.0, 1.0]` frequency bars.
pub struct SpectrumAnalyzer {
    fft: Arc<dyn Fft<f32>>,
    fft_size: usize,
    bars: usize,
    window: Vec<f32>,
    scratch: Vec<Complex<f32>>,
    prev_bass: f32,
}

impl SpectrumAnalyzer {
    #[must_use]
    pub fn new(fft_size: usize, bars: usize) -> Self {
        let fft_size = fft_size.max(64).next_power_of_two();
        let bars = bars.max(4);
        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(fft_size);
        let window = (0..fft_size)
            .map(|i| {
                let phase = (2.0 * std::f32::consts::PI * i as f32) / (fft_size - 1) as f32;
                0.5 * (1.0 - phase.cos())
            })
            .collect();
        let scratch = vec![Complex::new(0.0, 0.0); fft_size];

        Self {
            fft,
            fft_size,
            bars,
            window,
            scratch,
            prev_bass: 0.0,
        }
    }

    /// Computes `(bars_out, beat_detected)` from PCM mono samples without allocating in the FFT buffer.
    pub fn process(&mut self, samples: &[f32], out_bars: &mut Vec<f32>) -> bool {
        out_bars.clear();
        out_bars.resize(self.bars, 0.0);

        for (i, slot) in self.scratch.iter_mut().enumerate() {
            let s = samples.get(i).copied().unwrap_or(0.0);
            *slot = Complex::new(s * self.window[i], 0.0);
        }
        self.fft.process(&mut self.scratch);

        let half = self.fft_size / 2;
        let norm = (self.fft_size as f32).sqrt();
        for (b, out) in out_bars.iter_mut().enumerate() {
            let start = (b * half) / self.bars;
            let end = (((b + 1) * half) / self.bars).max(start + 1).min(half);
            let mut sum = 0.0f32;
            for c in &self.scratch[start..end] {
                sum += c.norm() / norm;
            }
            let avg = sum / (end - start) as f32;
            *out = (avg * 0.25).clamp(0.0, 1.0);
        }

        let bass = out_bars.iter().take(2).copied().sum::<f32>() * 0.5;
        let beat = bass > 0.35 && bass > self.prev_bass * 1.25;
        self.prev_bass = bass;
        beat
    }
}
