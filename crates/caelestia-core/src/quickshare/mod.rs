//! Pure-Rust Quick Share (Nearby Share) service: protobuf wire, UKEY2/AES-GCM, Avahi, BlueZ, TCP.

pub mod proto {
    pub mod securegcm {
        include!(concat!(env!("OUT_DIR"), "/securegcm.rs"));
    }
    pub mod securemessage {
        include!(concat!(env!("OUT_DIR"), "/securemessage.rs"));
    }
    pub mod connections {
        include!(concat!(env!("OUT_DIR"), "/location.nearby.connections.rs"));
    }
    pub mod sharing {
        include!(concat!(env!("OUT_DIR"), "/sharing.nearby.rs"));
    }
}

pub mod ble;
pub mod connection;
pub mod crypto;
pub mod discovery;
pub mod endpoint_info;
pub mod service;

pub use connection::{resolve_safe_receive_path, sanitize_receive_filename};
pub use crypto::{Ukey2Keys, Ukey2Session};
pub use discovery::AvahiDiscovery;
pub use service::{DEFAULT_QUICKSHARE_PORT, QuickShareDevice, QuickShareService, TransferRecord};
