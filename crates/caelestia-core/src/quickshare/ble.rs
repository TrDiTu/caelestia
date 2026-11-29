//! BlueZ D-Bus BLE wakeup beacon discovery/advertisement (`org.bluez`).

use std::collections::HashMap;

use zbus::{Connection, OwnedObjectPath, OwnedVariant};

use crate::CoreError;

pub const QUICKSHARE_BLE_SERVICE_UUID: &str = "0000fe2c-0000-1000-8000-00805f9b34fb";

#[derive(Clone)]
pub struct BleWakeupClient {
    system_conn: Connection,
}

impl BleWakeupClient {
    #[must_use]
    pub const fn new(system_conn: Connection) -> Self {
        Self { system_conn }
    }

    /// Queries BlueZ `GetManagedObjects` to find the first Bluetooth adapter object path.
    pub async fn find_adapter_path(&self) -> Result<Option<String>, CoreError> {
        let reply = self
            .system_conn
            .call_method(
                Some("org.bluez"),
                "/",
                Some("org.freedesktop.DBus.ObjectManager"),
                "GetManagedObjects",
                &(),
            )
            .await?;

        type ManagedObjects =
            HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedVariant>>>;
        let objects: ManagedObjects = reply.body().deserialize()?;
        let found = objects
            .into_iter()
            .find(|(_, ifaces)| ifaces.contains_key("org.bluez.Adapter1"))
            .map(|(path, _)| path.to_string());
        Ok(found)
    }
}
