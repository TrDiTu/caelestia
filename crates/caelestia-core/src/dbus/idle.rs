//! Idle inhibition (`org.freedesktop.ScreenSaver`) and Feral GameMode (`com.feralinteractive.GameMode`) clients.

use zbus::Connection;

use crate::CoreError;

/// Cookie-tracked freedesktop ScreenSaver idle inhibitor.
pub struct IdleInhibitorClient {
    conn: Connection,
    cookie: Option<u32>,
}

impl IdleInhibitorClient {
    /// Connects to the session D-Bus.
    pub async fn connect() -> Result<Self, CoreError> {
        let conn = Connection::session().await?;
        Ok(Self { conn, cookie: None })
    }

    /// Returns whether idle inhibition is currently active.
    #[must_use]
    pub const fn is_inhibited(&self) -> bool {
        self.cookie.is_some()
    }

    /// Inhibits idle/screensaver if not already inhibited.
    pub async fn inhibit(&mut self, app_name: &str, reason: &str) -> Result<u32, CoreError> {
        if let Some(c) = self.cookie {
            return Ok(c);
        }
        let proxy = zbus::Proxy::new(
            &self.conn,
            "org.freedesktop.ScreenSaver",
            "/org/freedesktop/ScreenSaver",
            "org.freedesktop.ScreenSaver",
        )
        .await?;
        let cookie: u32 = proxy.call("Inhibit", &(app_name, reason)).await?;
        self.cookie = Some(cookie);
        Ok(cookie)
    }

    /// Releases any active idle inhibition cookie.
    pub async fn uninhibit(&mut self) -> Result<(), CoreError> {
        let Some(cookie) = self.cookie.take() else {
            return Ok(());
        };
        let proxy = zbus::Proxy::new(
            &self.conn,
            "org.freedesktop.ScreenSaver",
            "/org/freedesktop/ScreenSaver",
            "org.freedesktop.ScreenSaver",
        )
        .await?;
        let _: () = proxy.call("UnInhibit", &(cookie,)).await?;
        Ok(())
    }
}

/// Feral GameMode D-Bus client (`com.feralinteractive.GameMode`).
pub struct GameModeClient {
    conn: Connection,
}

impl GameModeClient {
    /// Connects to the session D-Bus.
    pub async fn connect() -> Result<Self, CoreError> {
        let conn = Connection::session().await?;
        Ok(Self { conn })
    }

    /// Queries the number of active GameMode clients (`0` if daemon is inactive).
    pub async fn client_count(&self) -> Result<i32, CoreError> {
        let proxy = zbus::Proxy::new(
            &self.conn,
            "com.feralinteractive.GameMode",
            "/com/feralinteractive/GameMode",
            "com.feralinteractive.GameMode",
        )
        .await?;
        let count: i32 = proxy.get_property("ClientCount").await?;
        Ok(count)
    }
}
