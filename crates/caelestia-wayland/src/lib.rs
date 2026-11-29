//! Zero-fork Wayland <-> `iced_wgpu` bridge and KWin protocol integration.

pub const CRATE_NAME: &str = "caelestia-wayland";

#[cfg(test)]
mod tests {
    use super::CRATE_NAME;

    #[test]
    fn crate_metadata_is_valid() {
        assert_eq!(CRATE_NAME, "caelestia-wayland");
    }
}
