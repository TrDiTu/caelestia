//! Converts a Qt Linguist `.ts` XML file into a Fluent `.ftl` file atomically.

use std::collections::BTreeMap;
use std::env;
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

use caelestia_config::sanitize_ftl_id;
use quick_xml::Reader;
use quick_xml::events::Event;
use tempfile::NamedTempFile;

#[derive(Default)]
struct TsCatalog {
    entries: BTreeMap<String, String>,
}

impl TsCatalog {
    fn from_ts_xml(xml: &str) -> Result<Self, Box<dyn std::error::Error>> {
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
                    if name == "context" {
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
                    let text = quick_xml::escape::unescape(&raw)?.into_owned();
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

    fn to_ftl(&self) -> String {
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

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let input = args.next().ok_or("usage: ts2ftl <input.ts> <output.ftl>")?;
    let output = args.next().ok_or("usage: ts2ftl <input.ts> <output.ftl>")?;

    let xml = std::fs::read_to_string(&input)?;
    let ftl = TsCatalog::from_ts_xml(&xml)?.to_ftl();

    let out_path = Path::new(&output);
    let parent = out_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent)?;
    let mut tmp = NamedTempFile::new_in(parent)?;
    tmp.write_all(ftl.as_bytes())?;
    tmp.as_file().sync_all()?;
    tmp.persist(out_path)?;
    Ok(())
}

fn main() -> ExitCode {
    if let Err(err) = run() {
        eprintln!("ts2ftl: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
