//! `caelestia status`, `version`, `check-updates`, and `update` subcommands.

use std::process::Command;

use anyhow::Result;
use clap::Args;

use crate::commands::shell::resolve_socket_path;

#[derive(Debug, Args)]
pub struct CheckUpdatesArgs {
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct UpdateArgs {
    pub git_ref: Option<String>,
}

pub fn run_status() -> Result<()> {
    let sock = resolve_socket_path().ok();
    let ipc_live = sock.as_ref().is_some_and(|p| p.exists());
    println!(
        "crates: {} + {}\nipc_socket_present: {ipc_live}",
        caelestia_config::CRATE_NAME,
        caelestia_core::CRATE_NAME
    );
    Ok(())
}

pub fn run_version() {
    println!("caelestia {}", env!("CARGO_PKG_VERSION"));
}

pub fn run_check_updates(args: CheckUpdatesArgs) -> Result<()> {
    let output = Command::new("checkupdates").output();
    match output {
        Ok(out) => {
            let lines: Vec<String> = String::from_utf8_lossy(&out.stdout)
                .lines()
                .map(str::to_string)
                .collect();
            if args.json {
                println!(
                    "{}",
                    serde_json::json!({ "count": lines.len(), "updates": lines })
                );
            } else {
                println!("{} updates available", lines.len());
            }
        }
        Err(_) => {
            if args.json {
                println!("{}", serde_json::json!({ "count": 0, "updates": [] }));
            } else {
                println!("0 updates available");
            }
        }
    }
    Ok(())
}

pub fn run_update(args: UpdateArgs) -> Result<()> {
    let mut cmd = Command::new("caelestia-update");
    if let Some(r) = args.git_ref {
        cmd.arg(r);
    }
    let status = cmd.status()?;
    if !status.success() {
        anyhow::bail!("caelestia-update exited with {status}");
    }
    Ok(())
}
