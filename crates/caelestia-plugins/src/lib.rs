//! Plugin host runtime replacing dynamic QML plugin loading.

pub const CRATE_NAME: &str = "caelestia-plugins";

#[cfg(test)]
mod tests {
    use super::CRATE_NAME;

    #[test]
    fn crate_metadata_is_valid() {
        assert_eq!(CRATE_NAME, "caelestia-plugins");
    }
}
