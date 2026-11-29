//! Tier 2 headless integration tests for Phase 1E services (`caelestia-core`).

use std::os::unix::fs::PermissionsExt;

use caelestia_core::dbus::{KbLayoutClient, qrgb_to_hex};
use caelestia_core::services::{
    AiToolRequest, AiToolRouter, CalendarService, DiscordRpcClient, TimeService, TimerStore,
    UpdateChecker, WallpaperService, WeatherClient,
};
use caelestia_core::system::{DiskMonitor, DisplayManager, EasyEffectsClient, RecorderState};

#[test]
fn display_manager_parses_kscreen_and_blocks_injection() -> Result<(), Box<dyn std::error::Error>> {
    let json = r#"{"outputs":[{"name":"eDP-1","enabled":true,"priority":1,"scale":1.5,"pos":{"x":0,"y":0},"currentModeId":"1","modes":[{"id":"1","size":{"width":1920,"height":1200},"refreshRate":60.0}]}]}"#;
    let outputs = DisplayManager::parse_kscreen_json(json)?;
    assert_eq!(outputs.len(), 1);
    assert_eq!(outputs[0].name, "eDP-1");
    assert!(DisplayManager::build_apply_args("eDP-1", 1.5, 0, 0).is_ok());
    assert!(DisplayManager::build_apply_args("eDP-1 && whoami", 1.0, 0, 0).is_err());
    Ok(())
}

#[test]
fn wallpaper_state_is_0600_and_blocks_traversal() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let wall = dir.path().join("bg.png");
    std::fs::write(&wall, b"png")?;
    WallpaperService::write_current_state(dir.path(), &wall)?;
    let mode = std::fs::metadata(dir.path().join("current.txt"))?
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o600);
    assert!(WallpaperService::save_contained_image(dir.path(), "..", b"x").is_err());
    assert!(
        WallpaperService::save_contained_image(
            dir.path(),
            "huge.png",
            &vec![0u8; 17 * 1024 * 1024]
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn recorder_and_calendar_enforce_path_containment() -> Result<(), Box<dyn std::error::Error>> {
    let allowed = tempfile::tempdir()?;
    let outside = tempfile::tempdir()?;
    let leak_ics = outside.path().join("secret.ics");
    std::fs::write(&leak_ics, b"BEGIN:VCALENDAR\nEND:VCALENDAR\n")?;
    assert!(CalendarService::load_ics_file(&leak_ics, allowed.path()).is_err());
    assert!(
        RecorderState::validate_recording_path(&leak_ics.to_string_lossy(), allowed.path())
            .is_err()
    );
    Ok(())
}

#[test]
fn timers_updates_weather_discord_and_ai_boundaries() -> Result<(), Box<dyn std::error::Error>> {
    let mut timers = TimerStore::default();
    let id = timers.add("Focus", 10);
    assert!(!timers.has_running());
    timers.start(id);
    assert!(timers.has_running());
    assert_eq!(timers.tick(10), vec![id]);
    assert!(!timers.has_running());

    assert!(!TimeService::format_now("%Y").is_empty());
    assert!(!DiskMonitor::snapshot().is_empty());
    assert_eq!(qrgb_to_hex(0xff_aa_bb_cc), "#aabbcc");
    assert_eq!(UpdateChecker::parse_lines("rust 1.99 -> 1.100\n").len(), 1);
    assert!(EasyEffectsClient::load_preset("../evil").is_err());
    assert!(DiscordRpcClient::encode_frame(0, &"a".repeat(70_000)).is_err());
    assert!(
        AiToolRouter::dispatch(&AiToolRequest {
            tool: "exec_shell".into(),
            args: serde_json::Value::Null,
        })
        .is_err()
    );
    let ok_time = AiToolRouter::dispatch(&AiToolRequest {
        tool: "get_time".into(),
        args: serde_json::Value::Null,
    })?;
    assert!(ok_time.ok);

    let w = WeatherClient::parse_open_meteo_json(
        r#"{"current":{"temperature_2m":21.0,"apparent_temperature":20.5,"weather_code":0,"wind_speed_10m":5.0},"hourly":{"temperature_2m":[18.0,21.0]}}"#,
    )?;
    assert_eq!(w.icon_name, "clear_day");
    let _ = std::mem::size_of::<KbLayoutClient>();
    Ok(())
}
