//! D-Bus service integrations (`zbus`) for KDE Plasma 6 and freedesktop.

pub mod kwin;
pub mod notifications;
pub mod players;
pub mod shortcuts;
pub mod system;
pub mod tray;

pub use kwin::{KWinClient, WorkspaceTrackerClient};
pub use notifications::{NotifData, NotificationStore};
pub use players::{MprisManager, PlayerState};
pub use shortcuts::GlobalAccelClient;
pub use system::{KRunnerClient, NetworkClient, NightLightClient, PowerDevilClient, SessionClient};
pub use tray::{TrayItem, TrayWatcherClient};
