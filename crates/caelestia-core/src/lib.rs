//! Core desktop services: D-Bus, PipeWire, FFT, QuickShare, AppDB, and OCR.

pub const CRATE_NAME: &str = "caelestia-core";

#[cfg(test)]
mod tests {
    use super::CRATE_NAME;

    #[test]
    fn crate_metadata_is_valid() {
        assert_eq!(CRATE_NAME, "caelestia-core");
    }
}
