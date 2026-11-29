//! Typed `shell.json` configuration schemas matching `shell/plugin/src/Caelestia/Config/`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Root configuration serialized at `~/.config/caelestia/shell.json`.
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
    #[serde(rename = "dockPanel")]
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
    #[serde(rename = "tabSwitch")]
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

/// Top-level keys recognized in `shell.json`.
pub const KNOWN_ROOT_KEYS: &[&str] = &[
    "enabled",
    "ai",
    "appearance",
    "audio",
    "background",
    "bar",
    "border",
    "dashboard",
    "dockPanel",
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
    "tabSwitch",
    "utilities",
    "winfo",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct GeneralConfig {
    pub logo: String,
    #[serde(rename = "showOverFullscreen")]
    pub show_over_fullscreen: bool,
    pub language: String,
    #[serde(rename = "debugLogs")]
    pub debug_logs: bool,
    #[serde(rename = "checkUpdates")]
    pub check_updates: bool,
    #[serde(rename = "magicLampEnabled")]
    pub magic_lamp_enabled: bool,
    #[serde(rename = "caelestiaMode")]
    pub caelestia_mode: bool,
    #[serde(rename = "krohnkiteEnabled")]
    pub krohnkite_enabled: bool,
    #[serde(rename = "krohnkiteLastLayout")]
    pub krohnkite_last_layout: String,
    pub apps: BTreeMap<String, Vec<String>>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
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
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct FontStyleConfig {
    pub family: String,
    pub size: Option<f64>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AppearanceFontConfig {
    pub scale: f64,
    #[serde(rename = "followSystemScale")]
    pub follow_system_scale: bool,
    pub headline: FontStyleConfig,
    pub title: FontStyleConfig,
    pub body: FontStyleConfig,
    pub label: FontStyleConfig,
    pub mono: FontStyleConfig,
    pub icon: FontStyleConfig,
    pub clock: String,
    pub workspaces: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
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
                ..FontStyleConfig::default()
            },
            clock: "Rubik".to_string(),
            workspaces: "Rubik".to_string(),
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ScaleOrScalar {
    Scalar(f64),
    Obj {
        #[serde(default = "default_one")]
        scale: f64,
    },
}

const fn default_one() -> f64 {
    1.0
}

fn deserialize_scale_or_f64<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    match ScaleOrScalar::deserialize(deserializer)? {
        ScaleOrScalar::Scalar(v) => Ok(v),
        ScaleOrScalar::Obj { scale } => Ok(scale),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AppearanceAnimConfig {
    pub enabled: bool,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl Default for AppearanceAnimConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AppearanceTransparencyConfig {
    pub enabled: bool,
    pub base: f64,
    pub layers: f64,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl Default for AppearanceTransparencyConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            base: 0.85,
            layers: 0.4,
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AppearanceConfig {
    #[serde(rename = "deformScale")]
    pub deform_scale: f64,
    #[serde(deserialize_with = "deserialize_scale_or_f64")]
    pub rounding: f64,
    #[serde(deserialize_with = "deserialize_scale_or_f64")]
    pub spacing: f64,
    #[serde(deserialize_with = "deserialize_scale_or_f64")]
    pub padding: f64,
    pub font: AppearanceFontConfig,
    pub anim: AppearanceAnimConfig,
    pub transparency: AppearanceTransparencyConfig,
    #[serde(rename = "pitchBlack")]
    pub pitch_black: bool,
    pub islands: bool,
    pub blur: bool,
    #[serde(rename = "blurMask")]
    pub blur_mask: bool,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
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
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct OsdConfig {
    pub enabled: bool,
    #[serde(rename = "showOnHover")]
    pub show_on_hover: bool,
    #[serde(rename = "hideDelay")]
    pub hide_delay: u32,
    #[serde(rename = "hoverThickness")]
    pub hover_thickness: f64,
    #[serde(rename = "hoverWidth")]
    pub hover_width: f64,
    #[serde(rename = "enableBrightness")]
    pub enable_brightness: bool,
    #[serde(rename = "enableMicrophone")]
    pub enable_microphone: bool,
    #[serde(rename = "enableVolume")]
    pub enable_volume: bool,
    pub style: String,
    pub position: String,
    #[serde(rename = "showInFullscreen")]
    pub show_in_fullscreen: bool,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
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
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct BarConfig {
    pub enabled: bool,
    pub scale: f64,
    #[serde(rename = "previewScale")]
    pub preview_scale: f64,
    pub persistent: bool,
    pub islands: bool,
    #[serde(rename = "dodgeWindows")]
    pub dodge_windows: bool,
    #[serde(rename = "dodgeFocusedOnly")]
    pub dodge_focused_only: bool,
    #[serde(rename = "showOnHover")]
    pub show_on_hover: bool,
    #[serde(rename = "dragThreshold")]
    pub drag_threshold: i32,
    pub position: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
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
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct DockConfig {
    pub enabled: bool,
    pub persistent: bool,
    pub islands: bool,
    #[serde(rename = "dodgeWindows")]
    pub dodge_windows: bool,
    #[serde(rename = "dodgeFocusedOnly")]
    pub dodge_focused_only: bool,
    #[serde(rename = "autoHideDelay")]
    pub auto_hide_delay: u32,
    pub position: String,
    pub alignment: String,
    pub size: f64,
    #[serde(rename = "iconSize")]
    pub icon_size: f64,
    #[serde(rename = "floatingMargin")]
    pub floating_margin: f64,
    pub padding: f64,
    pub spacing: f64,
    #[serde(rename = "reserveSpace")]
    pub reserve_space: bool,
    #[serde(rename = "showOnHover")]
    pub show_on_hover: bool,
    #[serde(rename = "fixedLength")]
    pub fixed_length: bool,
    pub length: f64,
    #[serde(rename = "labelMode")]
    pub label_mode: String,
    #[serde(rename = "fixedLabelWidth")]
    pub fixed_label_width: bool,
    #[serde(rename = "pinnedApps")]
    pub pinned_apps: Vec<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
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
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ServiceConfig {
    #[serde(rename = "maxVolume")]
    pub max_volume: f64,
    #[serde(rename = "weatherLocation")]
    pub weather_location: String,
    #[serde(rename = "useFahrenheit")]
    pub use_fahrenheit: bool,
    #[serde(rename = "useTwelveHourClock")]
    pub use_twelve_hour_clock: bool,
    #[serde(rename = "clockFormat")]
    pub clock_format: String,
    #[serde(rename = "defaultPlayer")]
    pub default_player: String,
    #[serde(rename = "gpuType")]
    pub gpu_type: String,
    #[serde(rename = "smartScheme")]
    pub smart_scheme: bool,
    #[serde(rename = "lyricsArabicFont")]
    pub lyrics_arabic_font: String,
    #[serde(rename = "romanizeIndicLyrics")]
    pub romanize_indic_lyrics: bool,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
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
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct BorderConfig {
    pub thickness: i32,
    pub rounding: i32,
    pub smoothing: i32,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl Default for BorderConfig {
    fn default() -> Self {
        Self {
            thickness: 10,
            rounding: 25,
            smoothing: 20,
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct NotifsConfig {
    pub expire: bool,
    pub fullscreen: String,
    pub monitor: String,
    #[serde(rename = "defaultExpireTimeout")]
    pub default_expire_timeout: u32,
    #[serde(rename = "fullscreenExpireTimeout")]
    pub fullscreen_expire_timeout: u32,
    #[serde(rename = "clearThreshold")]
    pub clear_threshold: f64,
    #[serde(rename = "expandThreshold")]
    pub expand_threshold: i32,
    #[serde(rename = "actionOnClick")]
    pub action_on_click: bool,
    #[serde(rename = "groupPreviewNum")]
    pub group_preview_num: usize,
    #[serde(rename = "openExpanded")]
    pub open_expanded: bool,
    pub position: String,
    #[serde(rename = "maxPopups")]
    pub max_popups: usize,
    #[serde(rename = "maxNotifs")]
    pub max_notifs: usize,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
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
            extra: BTreeMap::new(),
        }
    }
}

macro_rules! section_stub {
    ($name:ident) => {
        #[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
        #[serde(default)]
        pub struct $name {
            #[serde(flatten)]
            pub fields: BTreeMap<String, serde_json::Value>,
        }
    };
}

section_stub!(AiConfig);
section_stub!(AudioConfig);
section_stub!(BackgroundConfig);
section_stub!(DashboardConfig);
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
    fn parses_nested_appearance_font_and_scale_objects() -> Result<(), serde_json::Error> {
        let json = r#"{
            "appearance": {
                "rounding": { "scale": 1.25 },
                "padding": 1.1,
                "font": {
                    "scale": 1.15,
                    "followSystemScale": false,
                    "body": { "family": "Inter" },
                    "title": { "family": "" }
                }
            }
        }"#;
        let cfg: ConfigRoot = serde_json::from_str(json)?;
        assert!((cfg.appearance.rounding - 1.25).abs() < f64::EPSILON);
        assert!((cfg.appearance.padding - 1.1).abs() < f64::EPSILON);
        assert!((cfg.appearance.font.scale - 1.15).abs() < f64::EPSILON);
        assert!(!cfg.appearance.font.follow_system_scale);
        assert_eq!(cfg.appearance.font.body.family, "Inter");
        assert_eq!(cfg.appearance.font.title.family, "");
        Ok(())
    }
}
