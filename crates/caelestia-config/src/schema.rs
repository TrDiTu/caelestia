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
    pub language: String,
    pub apps: BTreeMap<String, Vec<String>>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            language: "auto".to_string(),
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
            icon: FontStyleConfig::default(),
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
pub struct AppearanceConfig {
    #[serde(deserialize_with = "deserialize_scale_or_f64")]
    pub rounding: f64,
    #[serde(deserialize_with = "deserialize_scale_or_f64")]
    pub spacing: f64,
    #[serde(deserialize_with = "deserialize_scale_or_f64")]
    pub padding: f64,
    pub vibrancy: f64,
    pub blur: bool,
    #[serde(rename = "blurMask")]
    pub blur_mask: bool,
    #[serde(rename = "fontScale")]
    pub font_scale: f64,
    pub font: AppearanceFontConfig,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        Self {
            rounding: 1.0,
            spacing: 1.0,
            padding: 1.0,
            vibrancy: 0.8,
            blur: true,
            blur_mask: true,
            font_scale: 1.0,
            font: AppearanceFontConfig::default(),
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct OsdConfig {
    pub enabled: bool,
    pub style: String,
    pub position: String,
    #[serde(rename = "hideDelay")]
    pub hide_delay: u32,
    #[serde(rename = "enableVolume")]
    pub enable_volume: bool,
    #[serde(rename = "enableMicrophone")]
    pub enable_microphone: bool,
    #[serde(rename = "enableBrightness")]
    pub enable_brightness: bool,
    #[serde(rename = "hoverThickness")]
    pub hover_thickness: f64,
    #[serde(rename = "hoverWidth")]
    pub hover_width: f64,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl Default for OsdConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            style: "default".to_string(),
            position: "right".to_string(),
            hide_delay: 2000,
            enable_volume: true,
            enable_microphone: true,
            enable_brightness: true,
            hover_thickness: 4.0,
            hover_width: 120.0,
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct BarConfig {
    pub enabled: bool,
    pub persistent: bool,
    pub position: String,
    pub height: f64,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl Default for BarConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            persistent: true,
            position: "top".to_string(),
            height: 40.0,
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct DockConfig {
    pub enabled: bool,
    pub height: f64,
    #[serde(rename = "pinnedApps")]
    pub pinned_apps: Vec<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl Default for DockConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            height: 52.0,
            pinned_apps: Vec::new(),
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
section_stub!(BorderConfig);
section_stub!(DashboardConfig);
section_stub!(LauncherConfig);
section_stub!(LockConfig);
section_stub!(NexusConfig);
section_stub!(NotifsConfig);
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
