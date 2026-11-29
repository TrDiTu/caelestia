//! KDE keyboard layout service (`org.kde.keyboard` / `/Layouts`) over `zbus`.

use serde::{Deserialize, Serialize};
use zbus::Connection;

use crate::CoreError;

/// Single KDE keyboard layout entry returned by `org.kde.KeyboardLayouts.getLayoutsList`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyboardLayout {
    pub short_name: String,
    pub display_name: String,
    pub long_name: String,
}

/// Pure-`zbus` client replacing QML's `qdbus6` + `dbus-monitor` subprocesses.
pub struct KbLayoutClient {
    conn: Connection,
}

impl KbLayoutClient {
    /// Connects to the session D-Bus.
    pub async fn connect() -> Result<Self, CoreError> {
        let conn = Connection::session().await?;
        Ok(Self { conn })
    }

    /// Queries the active layout index (`org.kde.KeyboardLayouts.getLayout`).
    pub async fn current_index(&self) -> Result<u32, CoreError> {
        let proxy = zbus::Proxy::new(
            &self.conn,
            "org.kde.keyboard",
            "/Layouts",
            "org.kde.KeyboardLayouts",
        )
        .await?;
        let idx: u32 = proxy.call("getLayout", &()).await?;
        Ok(idx)
    }

    /// Queries the full list of configured layouts.
    pub async fn layouts(&self) -> Result<Vec<KeyboardLayout>, CoreError> {
        let proxy = zbus::Proxy::new(
            &self.conn,
            "org.kde.keyboard",
            "/Layouts",
            "org.kde.KeyboardLayouts",
        )
        .await?;
        let raw: Vec<(String, String, String)> = proxy.call("getLayoutsList", &()).await?;
        Ok(raw
            .into_iter()
            .map(|(short_name, display_name, long_name)| KeyboardLayout {
                short_name,
                display_name,
                long_name,
            })
            .collect())
    }

    /// Switches to the layout at `index`.
    pub async fn set_layout(&self, index: u32) -> Result<(), CoreError> {
        let proxy = zbus::Proxy::new(
            &self.conn,
            "org.kde.keyboard",
            "/Layouts",
            "org.kde.KeyboardLayouts",
        )
        .await?;
        let _: bool = proxy.call("setLayout", &(index,)).await?;
        Ok(())
    }
}
