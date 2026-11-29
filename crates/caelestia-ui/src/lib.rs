//! Iced shell surfaces, Material 3 components, and WGSL BlobRect/AmbientGlow shaders.

pub const CRATE_NAME: &str = "caelestia-ui";

#[cfg(test)]
mod tests {
    use super::CRATE_NAME;

    #[test]
    fn crate_metadata_is_valid() {
        assert_eq!(CRATE_NAME, "caelestia-ui");
    }
}
