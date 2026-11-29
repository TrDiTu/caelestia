//! System D-Bus clients: NightLight, PowerDevil, login1 Session, NetworkManager, KRunner.

use std::path::Path;

use zbus::{Connection, OwnedVariant};

use crate::CoreError;

/// Client for `org.kde.KWin.NightLight`.
#[derive(Clone)]
pub struct NightLightClient {
    conn: Connection,
}

impl NightLightClient {
    #[must_use]
    pub const fn new(conn: Connection) -> Self {
        Self { conn }
    }

    /// Reads whether Night Light is currently running and its current color temperature.
    pub async fn status(&self) -> Result<(bool, u32), CoreError> {
        let running = self.get_prop::<bool>("running").await?;
        let temp = self.get_prop::<u32>("currentTemperature").await?;
        Ok((running, temp))
    }

    async fn get_prop<T>(&self, prop: &str) -> Result<T, CoreError>
    where
        T: TryFrom<OwnedVariant>,
        T::Error: Into<zbus::Error>,
    {
        let reply = self
            .conn
            .call_method(
                Some("org.kde.KWin.NightLight"),
                "/org/kde/KWin/NightLight",
                Some("org.freedesktop.DBus.Properties"),
                "Get",
                &("org.kde.KWin.NightLight", prop),
            )
            .await?;
        let val: OwnedVariant = reply.body().deserialize()?;
        T::try_from(val).map_err(|e| CoreError::DBus(e.into()))
    }
}

/// Client for KDE PowerDevil brightness (`org.kde.org_kde_powerdevil`) with `/sys/class/backlight`.
#[derive(Clone)]
pub struct PowerDevilClient {
    conn: Connection,
}

impl PowerDevilClient {
    #[must_use]
    pub const fn new(conn: Connection) -> Self {
        Self { conn }
    }

    /// Queries normalized brightness `[0.0, 1.0]` from PowerDevil, falling back to sysfs.
    pub async fn brightness_ratio(&self) -> Result<f64, CoreError> {
        let max_reply = self
            .conn
            .call_method(
                Some("org.kde.org_kde_powerdevil"),
                "/org/kde/Solid/PowerManagement/Actions/BrightnessControl",
                Some("org.kde.Solid.PowerManagement.Actions.BrightnessControl"),
                "brightnessMax",
                &(),
            )
            .await;

        let cur_reply = self
            .conn
            .call_method(
                Some("org.kde.org_kde_powerdevil"),
                "/org/kde/Solid/PowerManagement/Actions/BrightnessControl",
                Some("org.kde.Solid.PowerManagement.Actions.BrightnessControl"),
                "brightness",
                &(),
            )
            .await;

        if let (Ok(max_m), Ok(cur_m)) = (max_reply, cur_reply) {
            let max_v: i32 = max_m.body().deserialize()?;
            let cur_v: i32 = cur_m.body().deserialize()?;
            if max_v > 0 {
                return Ok((cur_v as f64 / max_v as f64).clamp(0.0, 1.0));
            }
        }

        read_sysfs_backlight_ratio()
    }
}

fn read_sysfs_backlight_ratio() -> Result<f64, CoreError> {
    let dir = Path::new("/sys/class/backlight");
    if !dir.exists() {
        return Ok(1.0);
    }
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        let cur_p = path.join("brightness");
        let max_p = path.join("max_brightness");
        if cur_p.exists() && max_p.exists() {
            let cur: f64 = std::fs::read_to_string(cur_p)?
                .trim()
                .parse()
                .unwrap_or(1.0);
            let max: f64 = std::fs::read_to_string(max_p)?
                .trim()
                .parse()
                .unwrap_or(1.0);
            if max > 0.0 {
                return Ok((cur / max).clamp(0.0, 1.0));
            }
        }
    }
    Ok(1.0)
}

/// Client for `org.freedesktop.login1.Manager` (system bus).
#[derive(Clone)]
pub struct SessionClient {
    system_conn: Connection,
}

impl SessionClient {
    #[must_use]
    pub const fn new(system_conn: Connection) -> Self {
        Self { system_conn }
    }

    pub async fn can_suspend(&self) -> Result<String, CoreError> {
        let reply = self
            .system_conn
            .call_method(
                Some("org.freedesktop.login1"),
                "/org/freedesktop/login1",
                Some("org.freedesktop.login1.Manager"),
                "CanSuspend",
                &(),
            )
            .await?;
        Ok(reply.body().deserialize()?)
    }

    pub async fn lock_sessions(&self) -> Result<(), CoreError> {
        self.system_conn
            .call_method(
                Some("org.freedesktop.login1"),
                "/org/freedesktop/login1",
                Some("org.freedesktop.login1.Manager"),
                "LockSessions",
                &(),
            )
            .await?;
        Ok(())
    }
}

/// Client for `org.freedesktop.NetworkManager` (system bus) + VPN interface detection.
#[derive(Clone)]
pub struct NetworkClient {
    system_conn: Connection,
}

impl NetworkClient {
    #[must_use]
    pub const fn new(system_conn: Connection) -> Self {
        Self { system_conn }
    }

    /// Returns NetworkManager connectivity state (`0..=4`).
    pub async fn connectivity(&self) -> Result<u32, CoreError> {
        let reply = self
            .system_conn
            .call_method(
                Some("org.freedesktop.NetworkManager"),
                "/org/freedesktop/NetworkManager",
                Some("org.freedesktop.DBus.Properties"),
                "Get",
                &("org.freedesktop.NetworkManager", "Connectivity"),
            )
            .await?;
        let val: OwnedVariant = reply.body().deserialize()?;
        u32::try_from(val).map_err(CoreError::DBus)
    }

    /// Lists active VPN/tunnel network interfaces from `/sys/class/net` (`wg*`, `tailscale*`, `netbird*`, `tun*`).
    #[must_use]
    pub fn active_vpn_interfaces() -> Vec<String> {
        let Ok(entries) = std::fs::read_dir("/sys/class/net") else {
            return Vec::new();
        };
        entries
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|name| {
                name.starts_with("wg")
                    || name.starts_with("tailscale")
                    || name.starts_with("netbird")
                    || name.starts_with("tun")
            })
            .collect()
    }
}

/// Client for `org.kde.krunner`.
#[derive(Clone)]
pub struct KRunnerClient {
    conn: Connection,
}

impl KRunnerClient {
    #[must_use]
    pub const fn new(conn: Connection) -> Self {
        Self { conn }
    }

    pub async fn toggle_display(&self) -> Result<(), CoreError> {
        self.conn
            .call_method(
                Some("org.kde.krunner"),
                "/App",
                Some("org.kde.krunner.App"),
                "toggleDisplay",
                &(),
            )
            .await?;
        Ok(())
    }
}
