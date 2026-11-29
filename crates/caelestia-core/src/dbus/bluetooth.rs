//! BlueZ D-Bus client (`org.bluez`) for adapters, devices, and battery levels.

use std::collections::HashMap;

use zbus::{Connection, OwnedObjectPath, OwnedVariant};

use crate::CoreError;

/// Discovered BlueZ adapter state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BluetoothAdapter {
    pub path: String,
    pub name: String,
    pub address: String,
    pub powered: bool,
    pub discovering: bool,
}

/// Discovered BlueZ device state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BluetoothDevice {
    pub path: String,
    pub name: String,
    pub address: String,
    pub icon: String,
    pub connected: bool,
    pub paired: bool,
    pub trusted: bool,
    pub battery_percent: Option<u8>,
}

/// Snapshot of BlueZ adapters and devices.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BluetoothSnapshot {
    pub adapters: Vec<BluetoothAdapter>,
    pub devices: Vec<BluetoothDevice>,
}

/// Pure-`zbus` client for `org.bluez` on the system bus.
pub struct BluetoothClient {
    conn: Connection,
}

type ManagedObjects = HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedVariant>>>;

impl BluetoothClient {
    /// Connects to the system D-Bus for BlueZ access.
    pub async fn connect() -> Result<Self, CoreError> {
        let conn = Connection::system().await?;
        Ok(Self { conn })
    }

    /// Queries all BlueZ adapters and devices via `ObjectManager::GetManagedObjects`.
    pub async fn snapshot(&self) -> Result<BluetoothSnapshot, CoreError> {
        let proxy = zbus::Proxy::new(
            &self.conn,
            "org.bluez",
            "/",
            "org.freedesktop.DBus.ObjectManager",
        )
        .await?;
        let objects: ManagedObjects = proxy.call("GetManagedObjects", &()).await?;
        Ok(parse_managed_objects(&objects))
    }

    /// Powers the given adapter (`org.bluez.Adapter1.Powered`) on or off.
    pub async fn set_powered(&self, adapter_path: &str, powered: bool) -> Result<(), CoreError> {
        validate_bluez_path(adapter_path)?;
        let proxy =
            zbus::Proxy::new(&self.conn, "org.bluez", adapter_path, "org.bluez.Adapter1").await?;
        proxy.set_property("Powered", powered).await?;
        Ok(())
    }

    /// Starts or stops discovery on the given adapter.
    pub async fn set_discovery(&self, adapter_path: &str, active: bool) -> Result<(), CoreError> {
        validate_bluez_path(adapter_path)?;
        let proxy =
            zbus::Proxy::new(&self.conn, "org.bluez", adapter_path, "org.bluez.Adapter1").await?;
        let method = if active {
            "StartDiscovery"
        } else {
            "StopDiscovery"
        };
        let _: () = proxy.call(method, &()).await?;
        Ok(())
    }

    /// Connects or disconnects a BlueZ device (`org.bluez.Device1`).
    pub async fn set_connected(&self, device_path: &str, connect: bool) -> Result<(), CoreError> {
        validate_bluez_path(device_path)?;
        let proxy =
            zbus::Proxy::new(&self.conn, "org.bluez", device_path, "org.bluez.Device1").await?;
        let method = if connect { "Connect" } else { "Disconnect" };
        let _: () = proxy.call(method, &()).await?;
        Ok(())
    }
}

fn validate_bluez_path(path: &str) -> Result<(), CoreError> {
    if !path.starts_with("/org/bluez/") || path.contains("..") {
        return Err(CoreError::InvalidInput(format!(
            "invalid BlueZ object path: {path}"
        )));
    }
    Ok(())
}

fn prop_str(props: &HashMap<String, OwnedVariant>, key: &str) -> String {
    props
        .get(key)
        .and_then(|v| <&str>::try_from(v).ok())
        .unwrap_or_default()
        .to_string()
}

fn prop_bool(props: &HashMap<String, OwnedVariant>, key: &str) -> bool {
    props
        .get(key)
        .and_then(|v| bool::try_from(v).ok())
        .unwrap_or(false)
}

fn prop_u8(props: &HashMap<String, OwnedVariant>, key: &str) -> Option<u8> {
    props.get(key).and_then(|v| u8::try_from(v).ok())
}

fn parse_managed_objects(objects: &ManagedObjects) -> BluetoothSnapshot {
    let mut adapters = Vec::new();
    let mut devices = Vec::new();

    for (path, ifaces) in objects {
        let path_str = path.as_str().to_string();
        if let Some(props) = ifaces.get("org.bluez.Adapter1") {
            adapters.push(BluetoothAdapter {
                path: path_str.clone(),
                name: prop_str(props, "Alias"),
                address: prop_str(props, "Address"),
                powered: prop_bool(props, "Powered"),
                discovering: prop_bool(props, "Discovering"),
            });
        }
        if let Some(props) = ifaces.get("org.bluez.Device1") {
            let battery_percent = ifaces
                .get("org.bluez.Battery1")
                .and_then(|b| prop_u8(b, "Percentage"));
            devices.push(BluetoothDevice {
                path: path_str,
                name: prop_str(props, "Alias"),
                address: prop_str(props, "Address"),
                icon: prop_str(props, "Icon"),
                connected: prop_bool(props, "Connected"),
                paired: prop_bool(props, "Paired"),
                trusted: prop_bool(props, "Trusted"),
                battery_percent,
            });
        }
    }

    adapters.sort_by(|a, b| a.path.cmp(&b.path));
    devices.sort_by(|a, b| {
        b.connected
            .cmp(&a.connected)
            .then_with(|| a.name.cmp(&b.name))
    });
    BluetoothSnapshot { adapters, devices }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_bluez_paths_strictly() {
        assert!(validate_bluez_path("/org/bluez/hci0").is_ok());
        assert!(validate_bluez_path("/org/bluez/hci0/dev_AA_BB").is_ok());
        assert!(validate_bluez_path("/tmp/evil").is_err());
        assert!(validate_bluez_path("/org/bluez/../evil").is_err());
    }
}
