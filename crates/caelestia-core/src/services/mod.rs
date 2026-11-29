//! Higher-level shell services: weather, calendar, wallpapers, timers, updates, Discord RPC, and AI tools.

pub mod ai_tools;
pub mod calendar;
pub mod discord_rpc;
pub mod timers;
pub mod updates;
pub mod wallpapers;
pub mod weather;

pub use ai_tools::{AiToolRequest, AiToolResponse, AiToolRouter};
pub use calendar::{CalendarEvent, CalendarService};
pub use discord_rpc::DiscordRpcClient;
pub use timers::{TimeService, TimerEntry, TimerState, TimerStore};
pub use updates::{PackageUpdate, UpdateChecker};
pub use wallpapers::{WallhavenItem, WallpaperEntry, WallpaperService};
pub use weather::{WeatherClient, WeatherSnapshot};
