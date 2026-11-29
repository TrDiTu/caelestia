//! Quick Share service state, connection limits, and `0600` transfer history persistence.

use std::fs;
use std::io::Write;
use std::net::SocketAddr;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;
use tokio::net::TcpListener;

use crate::CoreError;

pub const DEFAULT_QUICKSHARE_PORT: u16 = 65000;
pub const MAX_QUICKSHARE_CONNECTIONS: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuickShareDevice {
    pub id: String,
    pub name: String,
    pub address: String,
    pub port: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferRecord {
    pub direction: String,
    pub file_name: String,
    pub file_path: PathBuf,
    pub device_name: String,
    pub timestamp_unix: i64,
}

pub struct QuickShareService {
    listen_port: u16,
    enabled: bool,
    visible: bool,
    max_connections: usize,
    history: Vec<TransferRecord>,
    history_path: PathBuf,
}

impl QuickShareService {
    #[must_use]
    pub fn new(history_path: PathBuf) -> Self {
        Self {
            listen_port: DEFAULT_QUICKSHARE_PORT,
            enabled: false,
            visible: false,
            max_connections: MAX_QUICKSHARE_CONNECTIONS,
            history: Vec::new(),
            history_path,
        }
    }

    #[must_use]
    pub const fn listen_port(&self) -> u16 {
        self.listen_port
    }

    #[must_use]
    pub const fn max_connections(&self) -> usize {
        self.max_connections
    }

    #[must_use]
    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }

    #[must_use]
    pub const fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.visible = false;
        }
    }

    pub fn set_visible(&mut self, visible: bool) {
        self.visible = self.enabled && visible;
    }

    /// Binds the Quick Share TCP listener only when called explicitly (zero idle sockets).
    pub async fn bind_listener(&self, addr: SocketAddr) -> Result<TcpListener, CoreError> {
        Ok(TcpListener::bind(addr).await?)
    }

    #[must_use]
    pub fn history(&self) -> &[TransferRecord] {
        &self.history
    }

    pub fn record_transfer(&mut self, entry: TransferRecord) -> Result<(), CoreError> {
        self.history.insert(0, entry);
        self.save_history()
    }

    pub fn load_history(&mut self) -> Result<(), CoreError> {
        if !self.history_path.exists() {
            return Ok(());
        }
        let raw = fs::read_to_string(&self.history_path)?;
        self.history = serde_json::from_str(&raw)?;
        Ok(())
    }

    pub fn save_history(&self) -> Result<(), CoreError> {
        save_json_0600(&self.history_path, &self.history)
    }
}

fn save_json_0600<T: Serialize>(path: &Path, value: &T) -> Result<(), CoreError> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| CoreError::InvalidInput("invalid history path".into()))?;
    fs::create_dir_all(parent)?;
    let mut tmp = NamedTempFile::new_in(parent)?;
    tmp.as_file()
        .set_permissions(fs::Permissions::from_mode(0o600))?;
    let json = serde_json::to_vec_pretty(value)?;
    tmp.write_all(&json)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path).map_err(|e| CoreError::Io(e.error))?;
    Ok(())
}
