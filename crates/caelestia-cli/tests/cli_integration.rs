//! Headless integration tests for `caelestia-cli` binary invocation.

use std::process::Command;

#[test]
fn cli_binary_prints_version_and_help() -> Result<(), Box<dyn std::error::Error>> {
    let bin = env!("CARGO_BIN_EXE_caelestia");
    let ver = Command::new(bin).arg("version").output()?;
    assert!(ver.status.success());

    let help = Command::new(bin).arg("--help").output()?;
    assert!(help.status.success());
    let stdout = String::from_utf8_lossy(&help.stdout);
    assert!(stdout.contains("check-updates"));
    assert!(stdout.contains("record"));
    Ok(())
}
