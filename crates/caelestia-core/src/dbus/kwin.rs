//! KWin D-Bus (`org.kde.KWin`, `/Caelestia/Workspaces`) and `caelestia-workspace-tracker` socket.

use std::path::PathBuf;

use tokio::net::UnixStream;
use zbus::Connection;

use crate::CoreError;

/// Client for KWin's session D-Bus APIs and the `workspace-tracker` C++ effect.
#[derive(Clone)]
pub struct KWinClient {
    conn: Connection,
}

impl KWinClient {
    /// Creates a new [`KWinClient`] bound to an existing session D-Bus connection.
    #[must_use]
    pub const fn new(conn: Connection) -> Self {
        Self { conn }
    }

    /// Checks whether KWin's `/Caelestia/Workspaces` D-Bus object is active.
    pub async fn is_workspace_tracker_active(&self) -> bool {
        self.conn
            .call_method(
                Some("org.kde.KWin"),
                "/Caelestia/Workspaces",
                Some("org.freedesktop.DBus.Introspectable"),
                "Introspect",
                &(),
            )
            .await
            .is_ok()
    }

    /// Returns the currently active virtual desktop index/ID reported by KWin.
    pub async fn current_desktop(&self) -> Result<i32, CoreError> {
        let reply = self
            .conn
            .call_method(
                Some("org.kde.KWin"),
                "/KWin",
                Some("org.kde.KWin"),
                "currentDesktop",
                &(),
            )
            .await?;
        Ok(reply.body().deserialize()?)
    }

    /// Switches to virtual desktop `desktop` (1-based) via KWin D-Bus.
    pub async fn set_current_desktop(&self, desktop: i32) -> Result<(), CoreError> {
        self.conn
            .call_method(
                Some("org.kde.KWin"),
                "/KWin",
                Some("org.kde.KWin"),
                "setCurrentDesktop",
                &(desktop,),
            )
            .await?;
        Ok(())
    }

    /// Toggles KWin's Overview (`WindowView1`) effect.
    pub async fn toggle_overview(&self) -> Result<(), CoreError> {
        self.conn
            .call_method(
                Some("org.kde.KWin"),
                "/org/kde/KWin/Effect/WindowView1",
                Some("org.kde.KWin.Effect.WindowView1"),
                "toggle",
                &(),
            )
            .await?;
        Ok(())
    }
}

/// Client for the `$XDG_RUNTIME_DIR/caelestia-workspace-tracker` Unix socket.
#[derive(Debug, Clone)]
pub struct WorkspaceTrackerClient {
    socket_path: PathBuf,
}

impl WorkspaceTrackerClient {
    /// Resolves the default socket path under `$XDG_RUNTIME_DIR`.
    pub fn default_runtime_socket() -> Result<Self, CoreError> {
        let runtime = std::env::var("XDG_RUNTIME_DIR")
            .map_err(|_| CoreError::MissingEnv("XDG_RUNTIME_DIR"))?;
        Ok(Self {
            socket_path: PathBuf::from(runtime).join("caelestia-workspace-tracker"),
        })
    }

    #[must_use]
    pub fn socket_path(&self) -> &std::path::Path {
        &self.socket_path
    }

    #[must_use]
    pub fn exists(&self) -> bool {
        self.socket_path.exists()
    }

    /// Connects to the `caelestia-workspace-tracker` Unix socket.
    pub async fn connect(&self) -> Result<UnixStream, CoreError> {
        Ok(UnixStream::connect(&self.socket_path).await?)
    }
}
