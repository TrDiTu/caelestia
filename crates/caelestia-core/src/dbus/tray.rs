//! System tray StatusNotifierWatcher client (`org.kde.StatusNotifierWatcher`).

use zbus::{Connection, OwnedVariant};

use crate::CoreError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayItem {
    pub service_and_path: String,
}

#[derive(Clone)]
pub struct TrayWatcherClient {
    conn: Connection,
}

impl TrayWatcherClient {
    #[must_use]
    pub const fn new(conn: Connection) -> Self {
        Self { conn }
    }

    /// Lists all `RegisteredStatusNotifierItems` currently registered in Plasma's SNI watcher.
    pub async fn list_items(&self) -> Result<Vec<TrayItem>, CoreError> {
        let reply = self
            .conn
            .call_method(
                Some("org.kde.StatusNotifierWatcher"),
                "/StatusNotifierWatcher",
                Some("org.freedesktop.DBus.Properties"),
                "Get",
                &(
                    "org.kde.StatusNotifierWatcher",
                    "RegisteredStatusNotifierItems",
                ),
            )
            .await?;
        let val: OwnedVariant = reply.body().deserialize()?;
        let items = Vec::<String>::try_from(val).map_err(CoreError::DBus)?;
        Ok(items
            .into_iter()
            .map(|service_and_path| TrayItem { service_and_path })
            .collect())
    }
}
