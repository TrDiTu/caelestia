//! Headless integration tests for `caelestia-config` public APIs.

use std::path::Path;

use caelestia_config::{ConfigStore, Scheme, Tokens, TranslationCatalog, parse_hex_rgba};

#[test]
fn all_repo_ftl_translations_load_natively() -> Result<(), Box<dyn std::error::Error>> {
    let trans_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shell/translations");
    let mut count = 0usize;
    for entry in std::fs::read_dir(&trans_dir)? {
        let path = entry?.path();
        if path.extension().and_then(|e| e.to_str()) == Some("ftl")
            && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
            && let Some(lang) = stem.strip_prefix("caelestia_")
        {
            let _catalog = TranslationCatalog::load_from_dir(&trans_dir, lang)?;
            count += 1;
        }
    }
    assert_eq!(
        count, 24,
        "expected all 24 .ftl files in shell/translations/"
    );
    Ok(())
}

#[test]
fn config_store_roundtrips_toml_with_zero_quarantine() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("config.toml");
    let store = ConfigStore::from_path(&path);

    let (mut cfg, report) = store.load_or_default()?;
    assert!(report.is_empty());

    cfg.bar.position = "top".to_string();
    cfg.osd.style = "pill".to_string();
    store.save_atomic(&cfg)?;

    let (reloaded, reload_report) = store.load_or_default()?;
    assert!(reload_report.is_empty());
    assert_eq!(reloaded.bar.position, "top");
    assert_eq!(reloaded.osd.style, "pill");

    let tokens = Tokens::from_appearance(&reloaded.appearance);
    assert!(tokens.font_body_medium > 0.0);
    Ok(())
}

#[test]
fn scheme_fallback_dark_has_valid_m3_palette() {
    let scheme = Scheme::fallback_dark();
    let primary = parse_hex_rgba(&scheme.colours.primary, None);
    assert!(primary.is_some());
}
