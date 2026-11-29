//! D-Bus service integrations (`zbus`) for KDE Plasma 6 and freedesktop.

pub mod bluetooth;
pub mod colorpicker;
pub mod idle;
pub mod kblayout;
pub mod kwin;
pub mod notifications;
pub mod players;
pub mod shortcuts;
pub mod system;
pub mod tray;

pub use bluetooth::{BluetoothAdapter, BluetoothClient, BluetoothDevice, BluetoothSnapshot};
pub use colorpicker::{copy_to_clipboard, format_rgb_hex, pick_kwin_color, qrgb_to_hex};
pub use idle::{GameModeClient, IdleInhibitorClient};
pub use kblayout::{KbLayoutClient, KeyboardLayout};
pub use kwin::{KWinClient, WorkspaceTrackerClient};
pub use notifications::{NotifData, NotificationStore};
pub use players::{MprisManager, PlayerState};
pub use shortcuts::GlobalAccelClient;
pub use system::{KRunnerClient, NetworkClient, NightLightClient, PowerDevilClient, SessionClient};
pub use tray::{TrayItem, TrayWatcherClient};
