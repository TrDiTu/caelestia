//! Configuration schemas, quarantine/migrations, Material 3 tokens, and Fluent i18n.

pub const CRATE_NAME: &str = "caelestia-config";

#[cfg(test)]
mod tests {
    use super::CRATE_NAME;

    #[test]
    fn crate_metadata_is_valid() {
        assert_eq!(CRATE_NAME, "caelestia-config");
    }
}
