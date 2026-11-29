//! `caelestia screenshot` and `caelestia record` subcommands (zero `sh -c`, `0700` runtime dir).

use std::fs;
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::path::PathBuf;
use std::process::Command;

use anyhow::{Context, Result};
use clap::Args;
use rustix::process::getuid;

#[derive(Debug, Args)]
pub struct ScreenshotArgs {
    /// Capture a screen region instead of the full screen.
    #[arg(short = 'r', long)]
    pub region: bool,
    /// Save screenshot to a specific path.
    #[arg(long, short = 'o')]
    pub save: Option<PathBuf>,
    /// Open screenshots directory.
    #[arg(long)]
    pub open: bool,
}

#[derive(Debug, Args)]
pub struct RecordArgs {
    /// Action: start, stop, status, or pause.
    #[arg(default_value = "status")]
    pub action: String,
    /// Capture a region instead of full screen.
    #[arg(short = 'r', long)]
    pub region: bool,
}

pub fn run_screenshot(args: ScreenshotArgs) -> Result<()> {
    let base_dir = dirs::picture_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Screenshots");
    fs::create_dir_all(&base_dir)?;

    if args.open {
        let _ = Command::new("xdg-open").arg(&base_dir).status();
        return Ok(());
    }

    let out_file = if let Some(custom) = args.save {
        if custom.as_os_str().to_string_lossy().contains('\0') {
            anyhow::bail!("invalid screenshot save path");
        }
        if let Some(parent) = custom.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent)?;
        }
        custom
    } else {
        base_dir.join("screenshot.png")
    };

    let mode_flag = if args.region { "-r" } else { "-f" };
    let status = Command::new("spectacle")
        .args(["-b", "-n", mode_flag, "-o"])
        .arg(&out_file)
        .status()?;
    if !status.success() {
        anyhow::bail!("spectacle failed with {status}");
    }

    let _ = Command::new("notify-send")
        .args([
            "-u",
            "low",
            "-a",
            "Caelestia Screenshot",
            "Screenshot Captured",
        ])
        .arg(format!("Saved to {}", out_file.display()))
        .status();
    println!("{}", out_file.display());
    Ok(())
}

pub fn run_record(args: RecordArgs) -> Result<()> {
    let uid = getuid().as_raw();
    let runtime = std::env::var("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .context("XDG_RUNTIME_DIR not set")?
        .join(format!("caelestia-{uid}"));

    if !runtime.exists() {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&runtime)?;
    }
    let meta = fs::metadata(&runtime)?;
    if meta.uid() != uid || (meta.mode() & 0o077) != 0 {
        anyhow::bail!("unsafe permissions/ownership on {}", runtime.display());
    }

    let state_dir = dirs::state_dir()
        .context("XDG_STATE_HOME not resolved")?
        .join("caelestia/record");
    fs::create_dir_all(&state_dir)?;
    let pid_file = state_dir.join("recorder.pid");

    match args.action.as_str() {
        "status" => {
            let active = pid_file.exists();
            println!("{}", if active { "recording" } else { "idle" });
        }
        "stop" => {
            if pid_file.exists() {
                let pid = fs::read_to_string(&pid_file)?.trim().to_string();
                let _ = Command::new("kill").args(["-INT", &pid]).status();
                let _ = fs::remove_file(&pid_file);
            }
        }
        "start" => {
            let mut cmd = Command::new("gpu-screen-recorder");
            cmd.args(["-w", "screen", "-f", "60"]);
            if args.region {
                cmd.arg("-region");
            }
            let status = cmd.status()?;
            if !status.success() {
                anyhow::bail!("gpu-screen-recorder failed with {status}");
            }
        }
        other => anyhow::bail!("unknown record action: {other}"),
    }
    Ok(())
}
