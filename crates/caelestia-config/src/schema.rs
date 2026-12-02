//! Typed `config.toml` configuration schemas for Caelestia.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Root configuration serialized at `~/.config/caelestia/config.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ConfigRoot {
    pub enabled: bool,
    pub ai: AiConfig,
    pub appearance: AppearanceConfig,
    pub audio: AudioConfig,
    pub background: BackgroundConfig,
    pub bar: BarConfig,
    pub border: BorderConfig,
    pub dashboard: DashboardConfig,
    pub dock_panel: DockConfig,
    pub general: GeneralConfig,
    pub launcher: LauncherConfig,
    pub lock: LockConfig,
    pub nexus: NexusConfig,
    pub notifs: NotifsConfig,
    pub osd: OsdConfig,
    pub overview: OverviewConfig,
    pub paths: UserPaths,
    pub services: ServiceConfig,
    pub session: SessionConfig,
    pub sidebar: SidebarConfig,
    pub tab_switch: TabSwitchConfig,
    pub utilities: UtilitiesConfig,
    pub winfo: WInfoConfig,
}

impl Default for ConfigRoot {
    fn default() -> Self {
        Self {
            enabled: true,
            ai: AiConfig::default(),
            appearance: AppearanceConfig::default(),
            audio: AudioConfig::default(),
            background: BackgroundConfig::default(),
            bar: BarConfig::default(),
            border: BorderConfig::default(),
            dashboard: DashboardConfig::default(),
            dock_panel: DockConfig::default(),
            general: GeneralConfig::default(),
            launcher: LauncherConfig::default(),
            lock: LockConfig::default(),
            nexus: NexusConfig::default(),
            notifs: NotifsConfig::default(),
            osd: OsdConfig::default(),
            overview: OverviewConfig::default(),
            paths: UserPaths::default(),
            services: ServiceConfig::default(),
            session: SessionConfig::default(),
            sidebar: SidebarConfig::default(),
            tab_switch: TabSwitchConfig::default(),
            utilities: UtilitiesConfig::default(),
            winfo: WInfoConfig::default(),
        }
    }
}

/// Top-level keys recognized in `config.toml`.
pub const KNOWN_ROOT_KEYS: &[&str] = &[
    "enabled",
    "ai",
    "appearance",
    "audio",
    "background",
    "bar",
    "border",
    "dashboard",
    "dock_panel",
    "general",
    "launcher",
    "lock",
    "nexus",
    "notifs",
    "osd",
    "overview",
    "paths",
    "services",
    "session",
    "sidebar",
    "tab_switch",
    "utilities",
    "winfo",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct GeneralConfig {
    pub logo: String,
    pub show_over_fullscreen: bool,
    pub language: String,
    pub debug_logs: bool,
    pub check_updates: bool,
    pub magic_lamp_enabled: bool,
    pub caelestia_mode: bool,
    pub krohnkite_enabled: bool,
    pub krohnkite_last_layout: String,
    pub apps: BTreeMap<String, Vec<String>>,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            logo: String::new(),
            show_over_fullscreen: false,
            language: "system".to_string(),
            debug_logs: false,
            check_updates: true,
            magic_lamp_enabled: true,
            caelestia_mode: false,
            krohnkite_enabled: false,
            krohnkite_last_layout: "BTree".to_string(),
            apps: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct FontStyleConfig {
    pub family: String,
    pub size: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AppearanceFontConfig {
    pub scale: f64,
    pub follow_system_scale: bool,
    pub headline: FontStyleConfig,
    pub title: FontStyleConfig,
    pub body: FontStyleConfig,
    pub label: FontStyleConfig,
    pub mono: FontStyleConfig,
    pub icon: FontStyleConfig,
    pub clock: String,
    pub workspaces: String,
}

impl Default for AppearanceFontConfig {
    fn default() -> Self {
        Self {
            scale: 1.0,
            follow_system_scale: true,
            headline: FontStyleConfig::default(),
            title: FontStyleConfig::default(),
            body: FontStyleConfig::default(),
            label: FontStyleConfig::default(),
            mono: FontStyleConfig::default(),
            icon: FontStyleConfig {
                family: "Material Symbols Rounded".to_string(),
                size: None,
            },
            clock: "Rubik".to_string(),
            workspaces: "Rubik".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AppearanceAnimDurationsConfig {
    pub scale: f64,
    pub small: u32,
    pub normal: u32,
    pub large: u32,
    pub extra_large: u32,
    pub expressive_fast_spatial: u32,
    pub expressive_default_spatial: u32,
    pub expressive_slow_spatial: u32,
    pub expressive_fast_effects: u32,
    pub expressive_default_effects: u32,
    pub expressive_slow_effects: u32,
}

impl Default for AppearanceAnimDurationsConfig {
    fn default() -> Self {
        Self {
            scale: 1.0,
            small: 200,
            normal: 400,
            large: 600,
            extra_large: 1000,
            expressive_fast_spatial: 350,
            expressive_default_spatial: 500,
            expressive_slow_spatial: 650,
            expressive_fast_effects: 150,
            expressive_default_effects: 200,
            expressive_slow_effects: 300,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AppearanceAnimCurvesConfig {
    pub emphasized: Vec<f64>,
    pub emphasized_accel: Vec<f64>,
    pub emphasized_decel: Vec<f64>,
    pub standard: Vec<f64>,
    pub standard_accel: Vec<f64>,
    pub standard_decel: Vec<f64>,
    pub expressive_fast_spatial: Vec<f64>,
    pub expressive_default_spatial: Vec<f64>,
    pub expressive_slow_spatial: Vec<f64>,
    pub expressive_fast_effects: Vec<f64>,
    pub expressive_default_effects: Vec<f64>,
    pub expressive_slow_effects: Vec<f64>,
}

impl Default for AppearanceAnimCurvesConfig {
    fn default() -> Self {
        Self {
            emphasized: vec![
                0.05,
                0.0,
                2.0 / 15.0,
                0.06,
                1.0 / 6.0,
                0.4,
                5.0 / 24.0,
                0.82,
                0.25,
                1.0,
                1.0,
                1.0,
            ],
            emphasized_accel: vec![0.3, 0.0, 0.8, 0.15, 1.0, 1.0],
            emphasized_decel: vec![0.05, 0.7, 0.1, 1.0, 1.0, 1.0],
            standard: vec![0.2, 0.0, 0.0, 1.0, 1.0, 1.0],
            standard_accel: vec![0.3, 0.0, 1.0, 1.0, 1.0, 1.0],
            standard_decel: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            expressive_fast_spatial: vec![0.42, 1.67, 0.21, 0.9, 1.0, 1.0],
            expressive_default_spatial: vec![0.38, 1.21, 0.22, 1.0, 1.0, 1.0],
            expressive_slow_spatial: vec![0.39, 1.29, 0.35, 0.98, 1.0, 1.0],
            expressive_fast_effects: vec![0.31, 0.94, 0.34, 1.0, 1.0, 1.0],
            expressive_default_effects: vec![0.34, 0.8, 0.34, 1.0, 1.0, 1.0],
            expressive_slow_effects: vec![0.34, 0.88, 0.34, 1.0, 1.0, 1.0],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AppearanceAnimConfig {
    pub enabled: bool,
    pub durations: AppearanceAnimDurationsConfig,
    pub curves: AppearanceAnimCurvesConfig,
}

impl AppearanceAnimConfig {
    /// Returns the scaled duration in ms, collapsing to `0` when animations are disabled.
    #[must_use]
    pub fn effective_duration_ms(&self, base_ms: u32) -> u32 {
        if !self.enabled {
            return 0;
        }
        let scale = if self.durations.scale.is_finite() {
            self.durations.scale.clamp(0.0, 10.0)
        } else {
            1.0
        };
        (f64::from(base_ms) * scale).round().max(0.0) as u32
    }
}

impl Default for AppearanceAnimConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            durations: AppearanceAnimDurationsConfig::default(),
            curves: AppearanceAnimCurvesConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AppearanceTransparencyConfig {
    pub enabled: bool,
    pub base: f64,
    pub layers: f64,
}

impl Default for AppearanceTransparencyConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            base: 0.85,
            layers: 0.4,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AppearanceConfig {
    pub deform_scale: f64,
    pub rounding: f64,
    pub spacing: f64,
    pub padding: f64,
    pub font: AppearanceFontConfig,
    pub anim: AppearanceAnimConfig,
    pub transparency: AppearanceTransparencyConfig,
    pub pitch_black: bool,
    pub islands: bool,
    pub blur: bool,
    pub blur_mask: bool,
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        Self {
            deform_scale: 1.0,
            rounding: 1.0,
            spacing: 1.0,
            padding: 1.0,
            font: AppearanceFontConfig::default(),
            anim: AppearanceAnimConfig::default(),
            transparency: AppearanceTransparencyConfig::default(),
            pitch_black: false,
            islands: false,
            blur: false,
            blur_mask: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct OsdConfig {
    pub enabled: bool,
    pub show_on_hover: bool,
    pub hide_delay: u32,
    pub hover_thickness: f64,
    pub hover_width: f64,
    pub enable_brightness: bool,
    pub enable_microphone: bool,
    pub enable_volume: bool,
    pub style: String,
    pub position: String,
    pub show_in_fullscreen: bool,
}

impl Default for OsdConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            show_on_hover: true,
            hide_delay: 2000,
            hover_thickness: 10.0,
            hover_width: 50.0,
            enable_brightness: true,
            enable_microphone: false,
            enable_volume: true,
            style: "default".to_string(),
            position: "bottom".to_string(),
            show_in_fullscreen: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct BarConfig {
    pub enabled: bool,
    pub scale: f64,
    pub preview_scale: f64,
    pub persistent: bool,
    pub islands: bool,
    pub dodge_windows: bool,
    pub dodge_focused_only: bool,
    pub show_on_hover: bool,
    pub drag_threshold: i32,
    pub position: String,
}

impl Default for BarConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            scale: 1.0,
            preview_scale: 1.0,
            persistent: true,
            islands: false,
            dodge_windows: false,
            dodge_focused_only: false,
            show_on_hover: true,
            drag_threshold: 20,
            position: "bottom".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct DockConfig {
    pub enabled: bool,
    pub persistent: bool,
    pub islands: bool,
    pub dodge_windows: bool,
    pub dodge_focused_only: bool,
    pub auto_hide_delay: u32,
    pub position: String,
    pub alignment: String,
    pub size: f64,
    pub icon_size: f64,
    pub floating_margin: f64,
    pub padding: f64,
    pub spacing: f64,
    pub reserve_space: bool,
    pub show_on_hover: bool,
    pub fixed_length: bool,
    pub length: f64,
    pub label_mode: String,
    pub fixed_label_width: bool,
    pub pinned_apps: Vec<String>,
}

impl Default for DockConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            persistent: true,
            islands: false,
            dodge_windows: false,
            dodge_focused_only: false,
            auto_hide_delay: 300,
            position: "bottom".to_string(),
            alignment: "center".to_string(),
            size: 56.0,
            icon_size: 48.0,
            floating_margin: 12.0,
            padding: 10.0,
            spacing: 8.0,
            reserve_space: true,
            show_on_hover: true,
            fixed_length: false,
            length: 100.0,
            label_mode: "none".to_string(),
            fixed_label_width: false,
            pinned_apps: vec!["firefox".to_string(), "org.kde.dolphin".to_string()],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ServiceConfig {
    pub max_volume: f64,
    pub weather_location: String,
    pub use_fahrenheit: bool,
    pub use_twelve_hour_clock: bool,
    pub clock_format: String,
    pub default_player: String,
    pub gpu_type: String,
    pub smart_scheme: bool,
    pub lyrics_arabic_font: String,
    pub romanize_indic_lyrics: bool,
}

impl Default for ServiceConfig {
    fn default() -> Self {
        Self {
            max_volume: 1.0,
            weather_location: String::new(),
            use_fahrenheit: false,
            use_twelve_hour_clock: false,
            clock_format: "auto".to_string(),
            default_player: "Spotify".to_string(),
            gpu_type: String::new(),
            smart_scheme: true,
            lyrics_arabic_font: String::new(),
            romanize_indic_lyrics: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct BorderConfig {
    pub thickness: i32,
    pub rounding: i32,
    pub smoothing: i32,
}

impl Default for BorderConfig {
    fn default() -> Self {
        Self {
            thickness: 10,
            rounding: 25,
            smoothing: 20,
        }
    }
}

impl BorderConfig {
    /// Minimum border thickness enforced by `BorderConfig.hpp` (`2px`).
    #[must_use]
    pub const fn min_thickness() -> i32 {
        2
    }

    /// Returns `thickness` clamped to at least [`Self::min_thickness`].
    #[must_use]
    pub fn clamped_thickness(&self) -> i32 {
        self.thickness.max(Self::min_thickness())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct DashboardPerformanceConfig {
    pub show_battery: bool,
    pub show_gpu: bool,
    pub show_cpu: bool,
    pub show_memory: bool,
    pub show_storage: bool,
    pub show_network: bool,
}

impl Default for DashboardPerformanceConfig {
    fn default() -> Self {
        Self {
            show_battery: true,
            show_gpu: true,
            show_cpu: true,
            show_memory: true,
            show_storage: true,
            show_network: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct DashboardConfig {
    pub enabled: bool,
    pub show_on_hover: bool,
    pub show_dashboard: bool,
    pub show_media: bool,
    pub show_performance: bool,
    pub show_weather: bool,
    pub show_notes: bool,
    pub show_terminal: bool,
    pub show_hyprland_splash: bool,
    pub colorize_media_gif: bool,
    pub use_media_shapes: bool,
    pub show_clock_seconds: bool,
    pub ambient_color: bool,
    pub ambient_opacity: f64,
    pub profile_pic_shape: i32,
    pub media_update_interval: u32,
    pub resource_update_interval: u32,
    pub drag_threshold: i32,
    pub hover_thickness: i32,
    pub hover_width: i32,
    pub performance: DashboardPerformanceConfig,
}

impl Default for DashboardConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            show_on_hover: true,
            show_dashboard: true,
            show_media: true,
            show_performance: true,
            show_weather: true,
            show_notes: true,
            show_terminal: false,
            show_hyprland_splash: false,
            colorize_media_gif: true,
            use_media_shapes: false,
            show_clock_seconds: false,
            ambient_color: true,
            ambient_opacity: 0.30,
            profile_pic_shape: 9,
            media_update_interval: 500,
            resource_update_interval: 1000,
            drag_threshold: 50,
            hover_thickness: 10,
            hover_width: 50,
            performance: DashboardPerformanceConfig::default(),
        }
    }
}

impl DashboardConfig {
    /// Returns `hover_width` clamped to `[0.0, 100.0]` percentage.
    #[must_use]
    pub fn clamped_hover_width(&self) -> f32 {
        (self.hover_width as f32).clamp(0.0, 100.0)
    }

    /// Returns `hover_thickness` clamped to `>= 0.0`.
    #[must_use]
    pub fn clamped_hover_thickness(&self) -> f32 {
        (self.hover_thickness as f32).max(0.0)
    }

    /// Returns `drag_threshold` clamped to `>= 0.0`.
    #[must_use]
    pub fn clamped_drag_threshold(&self) -> f32 {
        (self.drag_threshold as f32).max(0.0)
    }

    /// Returns `ambient_opacity` clamped to `[0.0, 1.0]`.
    #[must_use]
    pub fn clamped_ambient_opacity(&self) -> f32 {
        if self.ambient_opacity.is_finite() {
            (self.ambient_opacity as f32).clamp(0.0, 1.0)
        } else {
            0.30
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct NotifsConfig {
    pub expire: bool,
    pub fullscreen: String,
    pub monitor: String,
    pub default_expire_timeout: u32,
    pub fullscreen_expire_timeout: u32,
    pub clear_threshold: f64,
    pub expand_threshold: i32,
    pub action_on_click: bool,
    pub group_preview_num: usize,
    pub open_expanded: bool,
    pub position: String,
    pub max_popups: usize,
    pub max_notifs: usize,
}

impl Default for NotifsConfig {
    fn default() -> Self {
        Self {
            expire: true,
            fullscreen: "off".to_string(),
            monitor: "all".to_string(),
            default_expire_timeout: 5000,
            fullscreen_expire_timeout: 2000,
            clear_threshold: 0.3,
            expand_threshold: 20,
            action_on_click: false,
            group_preview_num: 3,
            open_expanded: false,
            position: "auto".to_string(),
            max_popups: 8,
            max_notifs: 50,
        }
    }
}

macro_rules! section_stub {
    ($name:ident) => {
        #[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
        #[serde(default)]
        pub struct $name {
            #[serde(flatten)]
            pub fields: BTreeMap<String, toml::Value>,
        }
    };
}

section_stub!(AiConfig);
section_stub!(AudioConfig);
section_stub!(BackgroundConfig);
section_stub!(LauncherConfig);
section_stub!(LockConfig);
section_stub!(NexusConfig);
section_stub!(OverviewConfig);
section_stub!(UserPaths);
section_stub!(SessionConfig);
section_stub!(SidebarConfig);
section_stub!(TabSwitchConfig);
section_stub!(UtilitiesConfig);
section_stub!(WInfoConfig);

#[cfg(test)]
mod tests {
    use super::ConfigRoot;

    #[test]
    fn parses_native_toml_config_and_roundtrips() -> Result<(), Box<dyn std::error::Error>> {
        let raw = r#"
[appearance]
rounding = 1.25
padding = 1.1

[appearance.font]
scale = 1.15
follow_system_scale = false

[appearance.font.body]
family = "Inter"

[bar]
position = "top"
"#;
        let cfg: ConfigRoot = toml::from_str(raw)?;
        assert!((cfg.appearance.rounding - 1.25).abs() < f64::EPSILON);
        assert!((cfg.appearance.padding - 1.1).abs() < f64::EPSILON);
        assert!((cfg.appearance.font.scale - 1.15).abs() < f64::EPSILON);
        assert!(!cfg.appearance.font.follow_system_scale);
        assert_eq!(cfg.appearance.font.body.family, "Inter");
        assert_eq!(cfg.bar.position, "top");

        let serialized = toml::to_string_pretty(&cfg)?;
        let reparsed: ConfigRoot = toml::from_str(&serialized)?;
        assert_eq!(cfg, reparsed);
        Ok(())
    }

    #[test]
    fn dashboard_and_border_configs_clamp_and_roundtrip() -> Result<(), Box<dyn std::error::Error>>
    {
        let raw = r#"
[border]
thickness = 0

[dashboard]
enabled = true
show_on_hover = false
show_media = false
show_clock_seconds = true
hover_thickness = -5
hover_width = 180
drag_threshold = 64
ambient_opacity = 1.8

[dashboard.performance]
show_gpu = false
"#;
        let cfg: ConfigRoot = toml::from_str(raw)?;
        assert_eq!(cfg.border.clamped_thickness(), 2);
        assert!(!cfg.dashboard.show_on_hover);
        assert!(!cfg.dashboard.show_media);
        assert!(cfg.dashboard.show_clock_seconds);
        assert!(!cfg.dashboard.performance.show_gpu);
        assert!((cfg.dashboard.clamped_hover_thickness() - 0.0).abs() < f32::EPSILON);
        assert!((cfg.dashboard.clamped_hover_width() - 100.0).abs() < f32::EPSILON);
        assert!((cfg.dashboard.clamped_drag_threshold() - 64.0).abs() < f32::EPSILON);
        assert!((cfg.dashboard.clamped_ambient_opacity() - 1.0).abs() < f32::EPSILON);
        Ok(())
    }
}
