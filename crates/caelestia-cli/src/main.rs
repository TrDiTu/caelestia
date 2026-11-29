//! Unified CLI replacing `src/bin/*` shell scripts.

use clap::Parser;

#[derive(Debug, Parser)]
#[command(name = "caelestia", version, about = "Caelestia KDE Shell CLI")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, clap::Subcommand)]
enum Command {
    /// Print workspace health and version status.
    Status,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    if let Some(Command::Status) = cli.command {
        println!(
            "{} + {}",
            caelestia_config::CRATE_NAME,
            caelestia_core::CRATE_NAME
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Cli;
    use clap::CommandFactory;

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }
}
