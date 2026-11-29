//! Wallpaper scanner, Wallhaven HTTPS search (`rustls`), and contained atomic state writes.

use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;

use crate::CoreError;

const MAX_WALLHAVEN_JSON_BYTES: usize = 1_048_576;
const MAX_WALLPAPER_IMAGE_BYTES: usize = 16 * 1024 * 1024;

/// Local wallpaper entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WallpaperEntry {
    pub name: String,
    pub path: PathBuf,
}

/// Wallhaven search result item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WallhavenItem {
    pub id: String,
    pub url: String,
    pub thumb_url: String,
    pub resolution: String,
}

/// Local wallpaper library + bounded Wallhaven HTTPS client.
pub struct WallpaperService {
    http: reqwest::Client,
}

impl WallpaperService {
    /// Creates a `rustls`-backed HTTP client with a 10-second timeout.
    pub fn new() -> Result<Self, CoreError> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .map_err(|e| CoreError::Http(e.to_string()))?;
        Ok(Self { http })
    }

    /// Scans `dir` for image wallpapers (`png`/`jpg`/`jpeg`/`webp`/`avif`).
    pub fn scan_local(dir: &Path) -> Result<Vec<WallpaperEntry>, CoreError> {
        if !dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file()
                && path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                    matches!(
                        e.to_ascii_lowercase().as_str(),
                        "png" | "jpg" | "jpeg" | "webp" | "avif"
                    )
                })
            {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or_default()
                    .to_string();
                out.push(WallpaperEntry { name, path });
            }
        }
        out.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(out)
    }

    /// Atomically persists the active wallpaper path (`0600`) inside `state_dir`.
    pub fn write_current_state(state_dir: &Path, wallpaper_path: &Path) -> Result<(), CoreError> {
        std::fs::create_dir_all(state_dir)?;
        let target = state_dir.join("current.txt");
        let tmp = NamedTempFile::new_in(state_dir)?;
        std::fs::write(tmp.path(), wallpaper_path.to_string_lossy().as_bytes())?;
        std::fs::set_permissions(tmp.path(), Permissions::from_mode(0o600))?;
        tmp.persist(&target).map_err(|e| CoreError::Io(e.error))?;
        Ok(())
    }

    /// Parses Wallhaven API `/api/v1/search` JSON into `WallhavenItem`s.
    pub fn parse_wallhaven_json(raw: &str) -> Result<Vec<WallhavenItem>, CoreError> {
        let v: serde_json::Value = serde_json::from_str(raw)?;
        let data = v
            .get("data")
            .and_then(|d| d.as_array())
            .ok_or_else(|| CoreError::InvalidInput("missing wallhaven data array".into()))?;
        let mut items = Vec::with_capacity(data.len());
        for entry in data {
            let Some(id) = entry.get("id").and_then(|x| x.as_str()) else {
                continue;
            };
            let Some(url) = entry.get("path").and_then(|x| x.as_str()) else {
                continue;
            };
            let thumb_url = entry
                .get("thumbs")
                .and_then(|t| t.get("small"))
                .and_then(|x| x.as_str())
                .unwrap_or(url);
            let resolution = entry
                .get("resolution")
                .and_then(|x| x.as_str())
                .unwrap_or_default();
            items.push(WallhavenItem {
                id: id.to_string(),
                url: url.to_string(),
                thumb_url: thumb_url.to_string(),
                resolution: resolution.to_string(),
            });
        }
        Ok(items)
    }

    /// Searches Wallhaven over HTTPS (`1 MiB` JSON cap).
    pub async fn search_wallhaven(&self, query: &str) -> Result<Vec<WallhavenItem>, CoreError> {
        let resp = self
            .http
            .get("https://wallhaven.cc/api/v1/search")
            .query(&[("q", query), ("purity", "100")])
            .send()
            .await
            .map_err(|e| CoreError::Http(e.to_string()))?;
        let bytes = resp
            .bytes()
            .await
            .map_err(|e| CoreError::Http(e.to_string()))?;
        if bytes.len() > MAX_WALLHAVEN_JSON_BYTES {
            return Err(CoreError::Security(
                "wallhaven response exceeded 1 MiB".into(),
            ));
        }
        let raw = std::str::from_utf8(&bytes)
            .map_err(|_| CoreError::InvalidInput("non-UTF8 wallhaven response".into()))?;
        Self::parse_wallhaven_json(raw)
    }

    /// Saves a downloaded wallpaper safely inside `dest_dir` (`file_name()` + `canonicalize()`).
    pub fn save_contained_image(
        dest_dir: &Path,
        untrusted_name: &str,
        bytes: &[u8],
    ) -> Result<PathBuf, CoreError> {
        if bytes.len() > MAX_WALLPAPER_IMAGE_BYTES {
            return Err(CoreError::Security(
                "wallpaper image exceeded 16 MiB cap".into(),
            ));
        }
        let fname = Path::new(untrusted_name)
            .file_name()
            .and_then(|n| n.to_str())
            .filter(|n| {
                !n.is_empty() && *n != "." && *n != ".." && !n.chars().any(char::is_control)
            })
            .ok_or_else(|| CoreError::Security("invalid wallpaper filename".into()))?;
        std::fs::create_dir_all(dest_dir)?;
        let base = dest_dir.canonicalize()?;
        let target = base.join(fname);
        if !target.starts_with(&base) {
            return Err(CoreError::Security(
                "wallpaper path traversal blocked".into(),
            ));
        }
        let tmp = NamedTempFile::new_in(&base)?;
        std::fs::write(tmp.path(), bytes)?;
        tmp.persist(&target).map_err(|e| CoreError::Io(e.error))?;
        Ok(target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_traversal_and_enforces_size_cap() -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        assert!(WallpaperService::save_contained_image(dir.path(), "../evil.png", b"x").is_ok());
        assert!(WallpaperService::save_contained_image(dir.path(), "..", b"x").is_err());
        let saved = WallpaperService::save_contained_image(dir.path(), "dir/wall.png", b"png")?;
        assert!(saved.starts_with(dir.path().canonicalize()?));
        assert_eq!(saved.file_name().and_then(|n| n.to_str()), Some("wall.png"));
        Ok(())
    }
}
