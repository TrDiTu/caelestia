//! Deterministic Elm/MVU shell state machine and lazy surface lifecycle commands.

use std::collections::HashSet;

use caelestia_config::schema::ConfigRoot;
use caelestia_config::theme::Scheme;
use caelestia_core::appdb::AppDb;
use caelestia_core::dbus::notifications::NotificationStore;
use caelestia_core::ipc::{IpcRequest, IpcResponse};
use caelestia_wayland::{
    Anchor, BridgeCommand, KeyboardInteractivity, Layer, LayerSurfaceSpec, OutputTarget, SurfaceId,
};

use crate::theme::UiTheme;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PanelKind {
    Bar,
    Dock,
    Launcher,
    Dashboard,
    Osd,
    Notifications,
}

impl PanelKind {
    #[must_use]
    pub const fn surface_id(self) -> SurfaceId {
        match self {
            Self::Bar => SurfaceId(1),
            Self::Dock => SurfaceId(2),
            Self::Launcher => SurfaceId(3),
            Self::Dashboard => SurfaceId(4),
            Self::Osd => SurfaceId(5),
            Self::Notifications => SurfaceId(6),
        }
    }

    #[must_use]
    pub fn from_target(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "bar" => Some(Self::Bar),
            "dock" => Some(Self::Dock),
            "launcher" => Some(Self::Launcher),
            "dashboard" | "nexus" => Some(Self::Dashboard),
            "osd" => Some(Self::Osd),
            "notifications" | "notifs" => Some(Self::Notifications),
            _ => None,
        }
    }

    #[must_use]
    pub fn default_spec(self, config: &ConfigRoot) -> LayerSurfaceSpec {
        let bar_h = config.bar.height.max(24.0) as u32;
        match self {
            Self::Bar => LayerSurfaceSpec {
                id: self.surface_id(),
                output: OutputTarget::Auto,
                layer: Layer::Top,
                anchor: Anchor::TOP | Anchor::LEFT | Anchor::RIGHT,
                size: (0, bar_h),
                exclusive_zone: bar_h as i32,
                margin: (0, 0, 0, 0),
                keyboard_interactivity: KeyboardInteractivity::None,
                namespace: "caelestia-bar".to_string(),
                visible: true,
                blur_regions: Vec::new(),
                input_regions: None,
            },
            Self::Dock => LayerSurfaceSpec {
                id: self.surface_id(),
                output: OutputTarget::Auto,
                layer: Layer::Top,
                anchor: Anchor::BOTTOM,
                size: (480, 56),
                exclusive_zone: 0,
                margin: (0, 0, 8, 0),
                keyboard_interactivity: KeyboardInteractivity::None,
                namespace: "caelestia-dock".to_string(),
                visible: true,
                blur_regions: Vec::new(),
                input_regions: None,
            },
            Self::Launcher => LayerSurfaceSpec {
                id: self.surface_id(),
                output: OutputTarget::Auto,
                layer: Layer::Overlay,
                anchor: Anchor::TOP,
                size: (640, 480),
                exclusive_zone: 0,
                margin: (64, 0, 0, 0),
                keyboard_interactivity: KeyboardInteractivity::OnDemand,
                namespace: "caelestia-launcher".to_string(),
                visible: true,
                blur_regions: Vec::new(),
                input_regions: None,
            },
            Self::Dashboard => LayerSurfaceSpec {
                id: self.surface_id(),
                output: OutputTarget::Auto,
                layer: Layer::Overlay,
                anchor: Anchor::TOP | Anchor::RIGHT,
                size: (420, 600),
                exclusive_zone: 0,
                margin: (44, 12, 0, 0),
                keyboard_interactivity: KeyboardInteractivity::OnDemand,
                namespace: "caelestia-dashboard".to_string(),
                visible: true,
                blur_regions: Vec::new(),
                input_regions: None,
            },
            Self::Osd => LayerSurfaceSpec {
                id: self.surface_id(),
                output: OutputTarget::Auto,
                layer: Layer::Overlay,
                anchor: Anchor::BOTTOM,
                size: (260, 56),
                exclusive_zone: 0,
                margin: (0, 0, 72, 0),
                keyboard_interactivity: KeyboardInteractivity::None,
                namespace: "caelestia-osd".to_string(),
                visible: true,
                blur_regions: Vec::new(),
                input_regions: Some(Vec::new()),
            },
            Self::Notifications => LayerSurfaceSpec {
                id: self.surface_id(),
                output: OutputTarget::Auto,
                layer: Layer::Overlay,
                anchor: Anchor::TOP | Anchor::RIGHT,
                size: (360, 240),
                exclusive_zone: 0,
                margin: (44, 12, 0, 0),
                keyboard_interactivity: KeyboardInteractivity::None,
                namespace: "caelestia-notifications".to_string(),
                visible: true,
                blur_regions: Vec::new(),
                input_regions: None,
            },
        }
    }
}

#[derive(Debug, Clone)]
pub enum ShellMsg {
    OpenPanel(PanelKind),
    ClosePanel(PanelKind),
    TogglePanel(PanelKind),
    DockOverlapChanged(bool),
    OsdTriggered { kind: String, value: f32 },
    ConfigReloaded(Box<ConfigRoot>),
    SchemeReloaded(Box<Scheme>),
    IpcCommand(IpcRequest),
    Quit,
}

pub struct ShellState {
    pub config: ConfigRoot,
    pub theme: UiTheme,
    pub open_panels: HashSet<PanelKind>,
    pub dock_hidden_by_overlap: bool,
    pub last_osd: Option<(String, f32)>,
    pub app_db: AppDb,
    pub notifications: NotificationStore,
}

impl ShellState {
    #[must_use]
    pub fn new(config: ConfigRoot, scheme: Scheme) -> Self {
        let theme = UiTheme::from_config(scheme, &config);
        let mut open_panels = HashSet::new();
        open_panels.insert(PanelKind::Bar);
        if config.dock_panel.enabled {
            open_panels.insert(PanelKind::Dock);
        }
        Self {
            config,
            theme,
            open_panels,
            dock_hidden_by_overlap: false,
            last_osd: None,
            app_db: AppDb::new(),
            notifications: NotificationStore::new(50),
        }
    }

    #[must_use]
    pub fn boot_specs(&self) -> Vec<LayerSurfaceSpec> {
        self.open_panels
            .iter()
            .map(|p| p.default_spec(&self.config))
            .collect()
    }

    pub fn update(&mut self, msg: ShellMsg) -> Vec<BridgeCommand> {
        match msg {
            ShellMsg::OpenPanel(panel) => self.open_panel(panel),
            ShellMsg::ClosePanel(panel) => self.close_panel(panel),
            ShellMsg::TogglePanel(panel) => {
                if self.open_panels.contains(&panel) {
                    self.close_panel(panel)
                } else {
                    self.open_panel(panel)
                }
            }
            ShellMsg::DockOverlapChanged(overlaps) => {
                if self.dock_hidden_by_overlap == overlaps {
                    return Vec::new();
                }
                self.dock_hidden_by_overlap = overlaps;
                if !self.open_panels.contains(&PanelKind::Dock) {
                    return Vec::new();
                }
                let margin_bottom = if overlaps { -64 } else { 8 };
                vec![
                    BridgeCommand::UpdateGeometry {
                        id: PanelKind::Dock.surface_id(),
                        size: (480, 56),
                        margin: (0, 0, margin_bottom, 0),
                        exclusive_zone: 0,
                    },
                    BridgeCommand::UpdateInputRegion {
                        id: PanelKind::Dock.surface_id(),
                        regions: if overlaps { Some(Vec::new()) } else { None },
                    },
                ]
            }
            ShellMsg::OsdTriggered { kind, value } => {
                self.last_osd = Some((kind, value.clamp(0.0, 1.0)));
                self.open_panel(PanelKind::Osd)
            }
            ShellMsg::ConfigReloaded(cfg) => {
                self.theme = UiTheme::from_config(self.theme.scheme.clone(), &cfg);
                self.config = *cfg;
                self.open_panels
                    .iter()
                    .map(|p| BridgeCommand::RequestRedraw(p.surface_id()))
                    .collect()
            }
            ShellMsg::SchemeReloaded(scheme) => {
                self.theme = UiTheme::from_config(*scheme, &self.config);
                self.open_panels
                    .iter()
                    .map(|p| BridgeCommand::RequestRedraw(p.surface_id()))
                    .collect()
            }
            ShellMsg::IpcCommand(req) => match req {
                IpcRequest::Quit => vec![BridgeCommand::Exit],
                IpcRequest::Call { target, method, .. } => {
                    if let Some(panel) = PanelKind::from_target(&target) {
                        match method.as_str() {
                            "open" => self.open_panel(panel),
                            "close" => self.close_panel(panel),
                            "toggle" => self.update(ShellMsg::TogglePanel(panel)),
                            _ => Vec::new(),
                        }
                    } else {
                        Vec::new()
                    }
                }
                IpcRequest::Ping | IpcRequest::Status | IpcRequest::ListCommands => Vec::new(),
            },
            ShellMsg::Quit => vec![BridgeCommand::Exit],
        }
    }

    /// Evaluates an IPC request into an [`IpcResponse`] and optional [`ShellMsg`].
    pub fn handle_ipc_query(&self, req: &IpcRequest) -> (IpcResponse, Option<ShellMsg>) {
        match req {
            IpcRequest::Ping => (IpcResponse::ok(serde_json::json!({ "pong": true })), None),
            IpcRequest::Status => (
                IpcResponse::ok(serde_json::json!({
                    "open_panels": self.open_panels.len(),
                    "dock_dodged": self.dock_hidden_by_overlap,
                    "notifications": self.notifications.len(),
                })),
                None,
            ),
            IpcRequest::ListCommands => (
                IpcResponse::ok(serde_json::json!([
                    "ping",
                    "status",
                    "quit",
                    "bar toggle",
                    "dock toggle",
                    "launcher toggle",
                    "dashboard toggle",
                    "osd close",
                    "notifications close"
                ])),
                None,
            ),
            IpcRequest::Call { target, method, .. } => {
                if PanelKind::from_target(target).is_some()
                    && matches!(method.as_str(), "open" | "close" | "toggle")
                {
                    (
                        IpcResponse::ok(serde_json::json!({ "dispatched": true })),
                        Some(ShellMsg::IpcCommand(req.clone())),
                    )
                } else {
                    (
                        IpcResponse::err(format!("unknown IPC target/method: {target}.{method}")),
                        None,
                    )
                }
            }
            IpcRequest::Quit => (
                IpcResponse::ok(serde_json::json!({ "quitting": true })),
                Some(ShellMsg::Quit),
            ),
        }
    }

    fn open_panel(&mut self, panel: PanelKind) -> Vec<BridgeCommand> {
        if !self.open_panels.insert(panel) {
            return vec![BridgeCommand::RequestRedraw(panel.surface_id())];
        }
        vec![BridgeCommand::CreateSurface(
            panel.default_spec(&self.config),
        )]
    }

    fn close_panel(&mut self, panel: PanelKind) -> Vec<BridgeCommand> {
        if !self.open_panels.remove(&panel) {
            return Vec::new();
        }
        let id = panel.surface_id();
        vec![
            BridgeCommand::UpdateBlur {
                id,
                regions: Vec::new(),
                visible: false,
            },
            BridgeCommand::CloseSurface(id),
        ]
    }
}
