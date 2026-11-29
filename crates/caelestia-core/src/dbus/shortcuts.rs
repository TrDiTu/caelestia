//! KDE GlobalAccel (`org.kde.kglobalaccel`) D-Bus shortcut client.

use zbus::{Connection, OwnedObjectPath};

use crate::CoreError;

/// Client for `org.kde.kglobalaccel` (`/kglobalaccel`).
#[derive(Clone)]
pub struct GlobalAccelClient {
    conn: Connection,
}

impl GlobalAccelClient {
    #[must_use]
    pub const fn new(conn: Connection) -> Self {
        Self { conn }
    }

    /// Lists all registered component object paths from `kglobalacceld`.
    pub async fn all_components(&self) -> Result<Vec<OwnedObjectPath>, CoreError> {
        let reply = self
            .conn
            .call_method(
                Some("org.kde.kglobalaccel"),
                "/kglobalaccel",
                Some("org.kde.KGlobalAccel"),
                "allComponents",
                &(),
            )
            .await?;
        Ok(reply.body().deserialize()?)
    }

    /// Lists human-readable `[component, action, ...]` main components.
    pub async fn all_main_components(&self) -> Result<Vec<Vec<String>>, CoreError> {
        let reply = self
            .conn
            .call_method(
                Some("org.kde.kglobalaccel"),
                "/kglobalaccel",
                Some("org.kde.KGlobalAccel"),
                "allMainComponents",
                &(),
            )
            .await?;
        Ok(reply.body().deserialize()?)
    }
}
