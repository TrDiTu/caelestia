//! Unified CLI replacing `src/bin/*` shell scripts.

mod commands;

use anyhow::Result;
use clap::{Parser, Subcommand};

use commands::media::{RecordArgs, ScreenshotArgs};
use commands::shell::ShellArgs;
use commands::system::{CheckUpdatesArgs, UpdateArgs};
use commands::theme::{SchemeArgs, WallpaperArgs};

#[derive(Debug, Parser)]
#[command(name = "caelestia", version, about = "Caelestia KDE Shell CLI")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Start the shell or send an authenticated IPC command.
    Shell(ShellArgs),
    /// Set or query the active wallpaper.
    Wallpaper(WallpaperArgs),
    /// Manage the Material 3 color scheme.
    Scheme(SchemeArgs),
    /// Capture a screenshot via Spectacle.
    Screenshot(ScreenshotArgs),
    /// Control screen recording.
    Record(RecordArgs),
    /// Check for pending system updates.
    CheckUpdates(CheckUpdatesArgs),
    /// Run shell update.
    Update(UpdateArgs),
    /// Print workspace health and IPC status.
    Status,
    /// Print CLI version.
    Version,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Some(Command::Shell(args)) => commands::shell::run(args),
        Some(Command::Wallpaper(args)) => commands::theme::run_wallpaper(args),
        Some(Command::Scheme(args)) => commands::theme::run_scheme(args),
        Some(Command::Screenshot(args)) => commands::media::run_screenshot(args),
        Some(Command::Record(args)) => commands::media::run_record(args),
        Some(Command::CheckUpdates(args)) => commands::system::run_check_updates(args),
        Some(Command::Update(args)) => commands::system::run_update(args),
        Some(Command::Status) | None => commands::system::run_status(),
        Some(Command::Version) => {
            commands::system::run_version();
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Cli;
    use clap::{CommandFactory, Parser};

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn cli_parses_all_subcommands() {
        assert!(Cli::try_parse_from(["caelestia", "status"]).is_ok());
        assert!(Cli::try_parse_from(["caelestia", "version"]).is_ok());
        assert!(Cli::try_parse_from(["caelestia", "shell", "-s"]).is_ok());
        assert!(Cli::try_parse_from(["caelestia", "shell", "nexus", "openPage", "0"]).is_ok());
        assert!(Cli::try_parse_from(["caelestia", "scheme", "get"]).is_ok());
        assert!(Cli::try_parse_from(["caelestia", "wallpaper", "-p"]).is_ok());
        assert!(Cli::try_parse_from(["caelestia", "screenshot", "--region"]).is_ok());
        assert!(Cli::try_parse_from(["caelestia", "record", "status"]).is_ok());
        assert!(Cli::try_parse_from(["caelestia", "check-updates"]).is_ok());
        assert!(Cli::try_parse_from(["caelestia", "update"]).is_ok());
    }
}
