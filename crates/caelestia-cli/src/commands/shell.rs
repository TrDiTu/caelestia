//! `caelestia shell` subcommand: Unix-socket IPC (`SO_PEERCRED`) and systemd control.

use std::path::PathBuf;
use std::process::Command;

use anyhow::Result;
use caelestia_core::ipc::{IpcClient, IpcRequest, IpcServer};
use clap::Args;

#[derive(Debug, Args)]
pub struct ShellArgs {
    /// Start the shell detached (accepted for parity; KDE runs under systemd).
    #[arg(short = 'd', long)]
    pub daemon: bool,
    /// Restart the shell service.
    #[arg(short = 'r', long)]
    pub restart: bool,
    /// List available shell IPC commands.
    #[arg(short = 's', long)]
    pub show: bool,
    /// Print recent shell journal logs.
    #[arg(short = 'l', long)]
    pub log: bool,
    /// Gracefully stop the running shell.
    #[arg(short = 'k', long)]
    pub kill: bool,
    /// IPC target/method/args (e.g. `ping` or `nexus openPage 0 8`).
    pub message: Vec<String>,
}

pub fn resolve_socket_path() -> Result<PathBuf> {
    if let Ok(override_path) = std::env::var("CAELESTIA_IPC_SOCKET")
        && !override_path.is_empty()
    {
        return Ok(PathBuf::from(override_path));
    }
    Ok(IpcServer::default_socket_path()?)
}

pub fn run(args: ShellArgs) -> Result<()> {
    if args.restart {
        run_status_cmd(
            "systemctl",
            &["--user", "restart", "caelestia-shell.service"],
        )?;
        return Ok(());
    }
    if args.log {
        run_status_cmd(
            "journalctl",
            &[
                "--user",
                "-u",
                "caelestia-shell.service",
                "-n",
                "100",
                "--no-pager",
            ],
        )?;
        return Ok(());
    }

    let req = if args.kill {
        IpcRequest::Quit
    } else if args.show {
        IpcRequest::ListCommands
    } else if !args.message.is_empty() {
        parse_message_request(&args.message)
    } else {
        run_status_cmd("systemctl", &["--user", "start", "caelestia-shell.service"])?;
        return Ok(());
    };

    let sock = resolve_socket_path()?;
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let resp = rt.block_on(IpcClient::send(&sock, &req))?;
    println!("{}", serde_json::to_string_pretty(&resp)?);
    if !resp.ok {
        anyhow::bail!(
            "shell IPC error: {}",
            resp.error.unwrap_or_else(|| "unknown".into())
        );
    }
    Ok(())
}

fn parse_message_request(parts: &[String]) -> IpcRequest {
    if parts.len() == 1 && parts[0].eq_ignore_ascii_case("ping") {
        return IpcRequest::Ping;
    }
    if parts.len() == 1 && parts[0].eq_ignore_ascii_case("status") {
        return IpcRequest::Status;
    }
    let target = parts.first().cloned().unwrap_or_default();
    let method = parts.get(1).cloned().unwrap_or_else(|| "call".into());
    let args = parts.get(2..).map(<[String]>::to_vec).unwrap_or_default();
    IpcRequest::Call {
        target,
        method,
        args,
    }
}

fn run_status_cmd(prog: &str, args: &[&str]) -> Result<()> {
    let status = Command::new(prog).args(args).status()?;
    if !status.success() {
        anyhow::bail!("{prog} exited with {status}");
    }
    Ok(())
}
