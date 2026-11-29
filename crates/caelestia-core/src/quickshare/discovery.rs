//! Avahi D-Bus mDNS discovery and service advertisement (`_FC9F5ED42C8A._tcp`).

use zbus::{Connection, OwnedObjectPath};

use crate::CoreError;

pub const QUICKSHARE_MDNS_TYPE: &str = "_FC9F5ED42C8A._tcp";

#[derive(Clone)]
pub struct AvahiDiscovery {
    system_conn: Connection,
}

impl AvahiDiscovery {
    #[must_use]
    pub const fn new(system_conn: Connection) -> Self {
        Self { system_conn }
    }

    /// Queries the Avahi daemon version string to check whether mDNS is reachable.
    pub async fn server_version(&self) -> Result<String, CoreError> {
        let reply = self
            .system_conn
            .call_method(
                Some("org.freedesktop.Avahi"),
                "/",
                Some("org.freedesktop.Avahi.Server"),
                "GetVersionString",
                &(),
            )
            .await?;
        Ok(reply.body().deserialize()?)
    }

    /// Opens an Avahi `ServiceBrowser` object path for `_FC9F5ED42C8A._tcp` on `local`.
    pub async fn start_browser(&self) -> Result<OwnedObjectPath, CoreError> {
        let reply = self
            .system_conn
            .call_method(
                Some("org.freedesktop.Avahi"),
                "/",
                Some("org.freedesktop.Avahi.Server"),
                "ServiceBrowserNew",
                &(-1_i32, -1_i32, QUICKSHARE_MDNS_TYPE, "local", 0_u32),
            )
            .await?;
        Ok(reply.body().deserialize()?)
    }
}
