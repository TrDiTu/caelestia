//! Native Fluent `.ftl` runtime translation catalog powered by `fluent-bundle`.

use std::path::Path;

use fluent_bundle::{FluentBundle, FluentResource};
use unic_langid::LanguageIdentifier;

use crate::ConfigError;

/// Runtime translation catalog powered by `fluent-bundle`.
pub struct TranslationCatalog {
    bundle: FluentBundle<FluentResource>,
}

impl Default for TranslationCatalog {
    fn default() -> Self {
        let langid: LanguageIdentifier = "en-US".parse().unwrap_or_default();
        Self {
            bundle: FluentBundle::new(vec![langid]),
        }
    }
}

impl TranslationCatalog {
    /// Resolves `"system"` / `""` from `LC_ALL`/`LC_MESSAGES`/`LANG` to a catalog language code.
    #[must_use]
    pub fn resolve_language(configured: &str) -> String {
        let trimmed = configured.trim();
        if !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case("system") {
            return trimmed.to_string();
        }
        for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(val) = std::env::var(var) {
                let code = val.split('.').next().unwrap_or("").trim();
                if !code.is_empty() && code != "C" && code != "POSIX" {
                    return code.to_string();
                }
            }
        }
        "en".to_string()
    }

    /// Loads the catalog for `configured_lang` from `dir`, falling back to base language or default.
    #[must_use]
    pub fn load_for_config(dir: &Path, configured_lang: &str) -> Self {
        let resolved = Self::resolve_language(configured_lang);
        if let Ok(cat) = Self::load_from_dir(dir, &resolved) {
            return cat;
        }
        if let Some((base, _)) = resolved.split_once(['_', '-'])
            && let Ok(cat) = Self::load_from_dir(dir, base)
        {
            return cat;
        }
        Self::default()
    }

    /// Builds a [`TranslationCatalog`] directly from a Fluent `.ftl` string.
    pub fn from_ftl(lang: &str, ftl: &str) -> Result<Self, ConfigError> {
        let normalized = lang.replace('_', "-");
        let langid: LanguageIdentifier = normalized
            .parse()
            .unwrap_or_else(|_| "en-US".parse().unwrap_or_default());
        let mut bundle = FluentBundle::new(vec![langid]);
        let resource = FluentResource::try_new(ftl.to_string())
            .map_err(|_| ConfigError::Fluent("failed to parse FTL resource".into()))?;
        bundle
            .add_resource(resource)
            .map_err(|_| ConfigError::Fluent("failed to add FTL resource".into()))?;
        Ok(Self { bundle })
    }

    /// Loads `caelestia_<lang>.ftl` directly from `dir` (zero XML overhead).
    pub fn load_from_dir(dir: &Path, lang: &str) -> Result<Self, ConfigError> {
        let ftl_path = dir.join(format!("caelestia_{lang}.ftl"));
        let ftl = std::fs::read_to_string(&ftl_path)?;
        Self::from_ftl(lang, &ftl)
    }

    /// Translates `(context, source)` returning the localized string, or `source` if missing.
    #[must_use]
    pub fn tr<'a>(&self, context: &str, source: &'a str) -> std::borrow::Cow<'a, str> {
        let id = sanitize_ftl_id(context, source);
        let Some(msg) = self.bundle.get_message(&id) else {
            return std::borrow::Cow::Borrowed(source);
        };
        let Some(pattern) = msg.value() else {
            return std::borrow::Cow::Borrowed(source);
        };
        let mut errors = Vec::new();
        let formatted = self.bundle.format_pattern(pattern, None, &mut errors);
        if errors.is_empty() {
            std::borrow::Cow::Owned(formatted.into_owned())
        } else {
            std::borrow::Cow::Borrowed(source)
        }
    }
}

/// Converts `(context, source)` into a valid Fluent identifier (`[a-zA-Z0-9_-]+`).
#[must_use]
pub fn sanitize_ftl_id(context: &str, source: &str) -> String {
    let mut id = String::with_capacity(context.len() + source.len() + 2);
    for ch in context.chars() {
        if ch.is_ascii_alphanumeric() {
            id.push(ch);
        } else {
            id.push('_');
        }
    }
    if id.is_empty() {
        id.push('m');
    }
    id.push_str("__");
    for ch in source.chars().take(64) {
        if ch.is_ascii_alphanumeric() {
            id.push(ch);
        } else {
            id.push('_');
        }
    }
    id
}
