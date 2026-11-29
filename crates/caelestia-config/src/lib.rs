//! Configuration schemas, quarantine/migrations, Material 3 tokens, and Fluent i18n.

pub mod i18n;
pub mod quarantine;
pub mod schema;
pub mod store;
pub mod theme;

use thiserror::Error;

pub use i18n::{TranslationCatalog, TsCatalog};
pub use quarantine::{QuarantineReport, parse_and_quarantine, write_quarantine_file};
pub use schema::ConfigRoot;
pub use store::ConfigStore;
pub use theme::{M3Palette, Scheme, Tokens, parse_hex_rgba};

pub const CRATE_NAME: &str = "caelestia-config";

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON parse/serialize error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("TOML parse error: {0}")]
    TomlDe(#[from] toml::de::Error),
    #[error("TOML serialize error: {0}")]
    TomlSer(#[from] toml::ser::Error),
    #[error("config file exceeds maximum size ({size} > {max} bytes)")]
    FileTooLarge { size: u64, max: u64 },
    #[error("file watcher error: {0}")]
    Watch(#[from] notify::Error),
    #[error("XML parse error: {0}")]
    Xml(#[from] quick_xml::Error),
    #[error("XML encoding error: {0}")]
    XmlEncoding(#[from] quick_xml::encoding::EncodingError),
    #[error("Fluent i18n error: {0}")]
    Fluent(String),
    #[error("missing XDG directory: {0}")]
    MissingXdgDir(&'static str),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quarantine_isolates_unknown_keys_and_bad_sections() -> Result<(), Box<dyn std::error::Error>>
    {
        let raw = r#"
unknown_legacy_key = 42
bar = "corrupt-not-a-table"

[osd]
enabled = false
style = "pill"
"#;

        let (cfg, report) = parse_and_quarantine(raw)?;
        assert!(!cfg.osd.enabled);
        assert_eq!(cfg.osd.style, "pill");
        assert!(report.unknown_root_keys.contains_key("unknown_legacy_key"));
        assert!(report.invalid_sections.contains_key("bar"));
        Ok(())
    }

    #[test]
    fn hex_rgba_parses_rgb_and_rgba() {
        let rgb = parse_hex_rgba("#ffb4a5", None);
        assert!(rgb.is_some());
        let rgba = parse_hex_rgba("1a111080", Some(0.5));
        assert_eq!(rgba.map(|c| c[3]), Some(0.5));
        assert_eq!(parse_hex_rgba("bad", None), None);
    }

    #[test]
    fn ts_xml_converts_to_fluent_and_translates() -> Result<(), Box<dyn std::error::Error>> {
        let ts = r#"<?xml version="1.0" encoding="utf-8"?>
        <TS version="2.1" language="ar">
          <context>
            <name>AboutPage</name>
            <message>
              <source>About</source>
              <translation>حول</translation>
            </message>
            <message>
              <source>Export failed</source>
              <translation type="unfinished"/>
            </message>
          </context>
        </TS>"#;

        let catalog = TranslationCatalog::from_ts_xml(ts)?;
        assert_eq!(catalog.tr("AboutPage", "About"), "حول");
        assert_eq!(catalog.tr("AboutPage", "Export failed"), "Export failed");
        Ok(())
    }
}
