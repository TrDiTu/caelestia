//! MPRIS2 media player discovery and playback controls (`org.mpris.MediaPlayer2.*`).

use std::collections::HashMap;

use zbus::{Connection, OwnedVariant};

use crate::CoreError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerState {
    pub bus_name: String,
    pub identity: String,
    pub playback_status: String,
    pub title: String,
    pub artist: String,
    pub art_url: String,
}

#[derive(Clone)]
pub struct MprisManager {
    conn: Connection,
}

impl MprisManager {
    #[must_use]
    pub const fn new(conn: Connection) -> Self {
        Self { conn }
    }

    /// Discovers all active `org.mpris.MediaPlayer2.*` bus names on the session bus.
    pub async fn list_players(&self) -> Result<Vec<String>, CoreError> {
        let proxy = zbus::fdo::DBusProxy::new(&self.conn).await?;
        let names = proxy.list_names().await?;
        Ok(names
            .into_iter()
            .filter(|n| n.as_str().starts_with("org.mpris.MediaPlayer2."))
            .map(|n| n.to_string())
            .collect())
    }

    /// Queries playback status and metadata for a specific MPRIS2 bus name.
    pub async fn inspect_player(&self, bus_name: &str) -> Result<PlayerState, CoreError> {
        let identity = self
            .get_prop::<String>(bus_name, "org.mpris.MediaPlayer2", "Identity")
            .await
            .unwrap_or_else(|_| bus_name.to_string());
        let playback_status = self
            .get_prop::<String>(bus_name, "org.mpris.MediaPlayer2.Player", "PlaybackStatus")
            .await
            .unwrap_or_else(|_| "Stopped".to_string());

        let meta: HashMap<String, OwnedVariant> = self
            .get_prop(bus_name, "org.mpris.MediaPlayer2.Player", "Metadata")
            .await
            .unwrap_or_default();

        let title = meta
            .get("xesam:title")
            .and_then(|v| v.downcast_ref::<&str>().ok().map(str::to_owned))
            .unwrap_or_default();
        let art_url = meta
            .get("mpris:artUrl")
            .and_then(|v| v.downcast_ref::<&str>().ok().map(str::to_owned))
            .unwrap_or_default();
        let artist = meta
            .get("xesam:artist")
            .and_then(|v| Vec::<String>::try_from(v.clone()).ok())
            .map(|list| list.join(", "))
            .unwrap_or_default();

        Ok(PlayerState {
            bus_name: bus_name.to_string(),
            identity,
            playback_status,
            title,
            artist,
            art_url,
        })
    }

    /// Sends `PlayPause`, `Next`, or `Previous` to an MPRIS2 player.
    pub async fn send_command(&self, bus_name: &str, method: &str) -> Result<(), CoreError> {
        self.conn
            .call_method(
                Some(bus_name),
                "/org/mpris/MediaPlayer2",
                Some("org.mpris.MediaPlayer2.Player"),
                method,
                &(),
            )
            .await?;
        Ok(())
    }

    async fn get_prop<T>(&self, dest: &str, iface: &str, prop: &str) -> Result<T, CoreError>
    where
        T: TryFrom<OwnedVariant>,
        T::Error: Into<zbus::Error>,
    {
        let reply = self
            .conn
            .call_method(
                Some(dest),
                "/org/mpris/MediaPlayer2",
                Some("org.freedesktop.DBus.Properties"),
                "Get",
                &(iface, prop),
            )
            .await?;
        let val: OwnedVariant = reply.body().deserialize()?;
        T::try_from(val).map_err(|e| CoreError::DBus(e.into()))
    }
}
