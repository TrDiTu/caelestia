//! Qt `.ts` XML -> Fluent `.ftl` converter and `fluent-bundle` translation catalog.

use std::collections::BTreeMap;

use fluent_bundle::{FluentBundle, FluentResource};
use quick_xml::Reader;
use quick_xml::events::Event;
use unic_langid::LanguageIdentifier;

use crate::ConfigError;

/// Parsed entries from a Qt `.ts` translation file.
#[derive(Debug, Clone, Default)]
pub struct TsCatalog {
    pub language: String,
    pub entries: BTreeMap<String, String>,
}

impl TsCatalog {
    /// Parses a Qt `.ts` XML file, extracting finished translations keyed by `context.source`.
    pub fn from_ts_xml(xml: &str) -> Result<Self, ConfigError> {
        let mut reader = Reader::from_str(xml);
        reader.config_mut().trim_text(true);

        let mut catalog = Self::default();
        let mut current_tag = String::new();
        let mut current_context = String::new();
        let mut current_source = String::new();
        let mut current_translation = String::new();
        let mut is_unfinished = false;
        let mut in_context = false;
        let mut in_message = false;

        loop {
            match reader.read_event()? {
                Event::Start(e) => {
                    let name = String::from_utf8_lossy(e.name().as_ref()).into_owned();
                    if name == "TS" {
                        for attr in e.attributes().flatten() {
                            if attr.key.as_ref() == b"language" {
                                catalog.language =
                                    String::from_utf8_lossy(&attr.value).into_owned();
                            }
                        }
                    } else if name == "context" {
                        in_context = true;
                        current_context.clear();
                    } else if name == "message" {
                        in_message = true;
                        current_source.clear();
                        current_translation.clear();
                        is_unfinished = false;
                    } else if name == "translation" {
                        for attr in e.attributes().flatten() {
                            if attr.key.as_ref() == b"type" && attr.value.as_ref() == b"unfinished"
                            {
                                is_unfinished = true;
                            }
                        }
                    }
                    current_tag = name;
                }
                Event::Empty(e) => {
                    if e.name().as_ref() == b"translation" {
                        is_unfinished = true;
                    }
                }
                Event::Text(e) => {
                    let raw = e.decode()?;
                    let text = quick_xml::escape::unescape(&raw)
                        .map_err(|err| ConfigError::Fluent(err.to_string()))?
                        .into_owned();
                    match current_tag.as_str() {
                        "name" if in_context && !in_message => current_context = text,
                        "source" if in_message => current_source = text,
                        "translation" if in_message && !is_unfinished => {
                            current_translation = text;
                        }
                        _ => {}
                    }
                }
                Event::End(e) => {
                    let name = String::from_utf8_lossy(e.name().as_ref()).into_owned();
                    if name == "message" {
                        if !is_unfinished
                            && !current_source.is_empty()
                            && !current_translation.is_empty()
                        {
                            let id = sanitize_ftl_id(&current_context, &current_source);
                            catalog.entries.insert(id, current_translation.clone());
                        }
                        in_message = false;
                    } else if name == "context" {
                        in_context = false;
                    }
                    current_tag.clear();
                }
                Event::Eof => break,
                _ => {}
            }
        }

        Ok(catalog)
    }

    /// Serializes parsed entries into a Fluent `.ftl` resource string.
    #[must_use]
    pub fn to_ftl(&self) -> String {
        let mut out = String::new();
        for (k, v) in &self.entries {
            let trimmed = v.replace(['\r', '\n'], " ");
            let trimmed = trimmed.trim();
            if trimmed.is_empty() {
                continue;
            }
            out.push_str(k);
            out.push_str(" = ");
            for ch in trimmed.chars() {
                match ch {
                    '{' => out.push_str("{\"{\"}"),
                    '}' => out.push_str("{\"}\"}"),
                    _ => out.push(ch),
                }
            }
            out.push('\n');
        }
        out
    }
}

/// Runtime translation catalog powered by `fluent-bundle`.
pub struct TranslationCatalog {
    bundle: FluentBundle<FluentResource>,
}

impl TranslationCatalog {
    /// Builds a [`TranslationCatalog`] directly from a Fluent `.ftl` string.
    pub fn from_ftl(lang: &str, ftl: &str) -> Result<Self, ConfigError> {
        let normalized = lang.replace('_', "-");
        let langid: LanguageIdentifier = normalized
            .parse()
            .unwrap_or_else(|_| "en-US".parse().unwrap_or_default());
        let mut bundle = FluentBundle::new(vec![langid]);
        let resource = FluentResource::try_new(ftl.to_string())
            .map_err(|_| ConfigError::Fluent("failed to parse generated FTL".into()))?;
        bundle
            .add_resource(resource)
            .map_err(|_| ConfigError::Fluent("failed to add FTL resource".into()))?;
        Ok(Self { bundle })
    }

    /// Builds a [`TranslationCatalog`] from a Qt `.ts` XML file.
    pub fn from_ts_xml(xml: &str) -> Result<Self, ConfigError> {
        let ts = TsCatalog::from_ts_xml(xml)?;
        let lang = if ts.language.is_empty() {
            "en-US"
        } else {
            ts.language.as_str()
        };
        Self::from_ftl(lang, &ts.to_ftl())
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
