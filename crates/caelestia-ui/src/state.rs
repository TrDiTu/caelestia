//! Deterministic Elm/MVU shell state machine and lazy surface lifecycle commands.

use std::collections::HashSet;
use std::path::PathBuf;

use caelestia_config::TranslationCatalog;
use caelestia_config::schema::ConfigRoot;
use caelestia_config::theme::Scheme;
use caelestia_core::appdb::AppDb;
use caelestia_core::dbus::notifications::NotificationStore;
use caelestia_core::ipc::{IpcRequest, IpcResponse};
use caelestia_wayland::{
    Anchor, BlurRect, BridgeCommand, KeyboardInteractivity, Layer, LayerSurfaceSpec, OutputTarget,
    SurfaceId,
};

use crate::drawers::{
    BlobInvertedRectSpec, DrawerId, DrawerRegistry, ExclusionsState, PanelRegion,
    RegistryScreenContext,
};
use crate::shaders::BlobGroupUniforms;
use crate::surfaces::dashboard::{DashboardState, DashboardTab, drawer_descriptor};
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
        let tokens = caelestia_config::theme::Tokens::from_appearance(&config.appearance);
        let bar_t = (tokens.bar_inner_width * config.bar.scale as f32)
            .round()
            .max(24.0) as u32;
        let dock_t = config.dock_panel.size.round().max(24.0) as u32;
        let dock_margin = config.dock_panel.floating_margin.round() as i32;
        let notifs_w = tokens.notifs_width.round().max(240.0) as u32;
        match self {
            Self::Bar => {
                let (anchor, size) = match config.bar.position.as_str() {
                    "top" => (Anchor::TOP | Anchor::LEFT | Anchor::RIGHT, (0, bar_t)),
                    "left" => (Anchor::LEFT | Anchor::TOP | Anchor::BOTTOM, (bar_t, 0)),
                    "right" => (Anchor::RIGHT | Anchor::TOP | Anchor::BOTTOM, (bar_t, 0)),
                    _ => (Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT, (0, bar_t)),
                };
                LayerSurfaceSpec {
                    id: self.surface_id(),
                    output: OutputTarget::Auto,
                    layer: Layer::Top,
                    anchor,
                    size,
                    exclusive_zone: bar_t as i32,
                    margin: (0, 0, 0, 0),
                    keyboard_interactivity: KeyboardInteractivity::None,
                    namespace: "caelestia-bar".to_string(),
                    visible: true,
                    blur_regions: Vec::new(),
                    input_regions: None,
                }
            }
            Self::Dock => {
                let (anchor, size, margin) = match config.dock_panel.position.as_str() {
                    "top" => (Anchor::TOP, (480, dock_t), (dock_margin, 0, 0, 0)),
                    "left" => (Anchor::LEFT, (dock_t, 480), (0, 0, 0, dock_margin)),
                    "right" => (Anchor::RIGHT, (dock_t, 480), (0, dock_margin, 0, 0)),
                    _ => (Anchor::BOTTOM, (480, dock_t), (0, 0, dock_margin, 0)),
                };
                LayerSurfaceSpec {
                    id: self.surface_id(),
                    output: OutputTarget::Auto,
                    layer: Layer::Top,
                    anchor,
                    size,
                    exclusive_zone: 0,
                    margin,
                    keyboard_interactivity: KeyboardInteractivity::None,
                    namespace: "caelestia-dock".to_string(),
                    visible: true,
                    blur_regions: Vec::new(),
                    input_regions: None,
                }
            }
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
                anchor: Anchor::TOP,
                size: (
                    (tokens.dashboard_weather_width
                        + tokens.dashboard_user_width
                        + tokens.dashboard_media_width
                        + tokens.spacing_medium * 2.0
                        + tokens.padding_large * 2.0)
                        .round() as u32,
                    500,
                ),
                exclusive_zone: 0,
                margin: (bar_t as i32 + 4, 0, 0, 0),
                keyboard_interactivity: KeyboardInteractivity::OnDemand,
                namespace: "caelestia-dashboard".to_string(),
                visible: true,
                blur_regions: Vec::new(),
                input_regions: None,
            },
            Self::Osd => {
                let anchor = match config.osd.position.as_str() {
                    "top" => Anchor::TOP,
                    "left" => Anchor::LEFT,
                    "right" => Anchor::RIGHT,
                    _ => Anchor::BOTTOM,
                };
                LayerSurfaceSpec {
                    id: self.surface_id(),
                    output: OutputTarget::Auto,
                    layer: Layer::Overlay,
                    anchor,
                    size: (260, dock_t),
                    exclusive_zone: 0,
                    margin: (0, 0, bar_t as i32 + 32, 0),
                    keyboard_interactivity: KeyboardInteractivity::None,
                    namespace: "caelestia-osd".to_string(),
                    visible: true,
                    blur_regions: Vec::new(),
                    input_regions: Some(Vec::new()),
                }
            }
            Self::Notifications => LayerSurfaceSpec {
                id: self.surface_id(),
                output: OutputTarget::Auto,
                layer: Layer::Overlay,
                anchor: Anchor::TOP | Anchor::RIGHT,
                size: (notifs_w, 240),
                exclusive_zone: 0,
                margin: (bar_t as i32 + 4, tokens.padding_medium as i32, 0, 0),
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
    SelectDashboardTab(usize),
    ConfigReloaded(Box<ConfigRoot>),
    SchemeReloaded(Box<Scheme>),
    IpcCommand(IpcRequest),
    Quit,
}

pub struct ShellState {
    pub config: ConfigRoot,
    pub theme: UiTheme,
    pub translations: TranslationCatalog,
    pub translations_dir: Option<PathBuf>,
    pub open_panels: HashSet<PanelKind>,
    pub dock_hidden_by_overlap: bool,
    pub last_osd: Option<(String, f32)>,
    pub app_db: AppDb,
    pub notifications: NotificationStore,
    pub drawer_registry: DrawerRegistry,
    pub dashboard: DashboardState,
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
        let max_notifs = config.notifs.max_notifs.max(1);
        let mut drawer_registry = DrawerRegistry::new();
        drawer_registry.register(drawer_descriptor(&config));
        drawer_registry.ensure_screen("default");
        Self {
            config,
            theme,
            translations: TranslationCatalog::default(),
            translations_dir: None,
            open_panels,
            dock_hidden_by_overlap: false,
            last_osd: None,
            app_db: AppDb::new(),
            notifications: NotificationStore::new(max_notifs),
            drawer_registry,
            dashboard: DashboardState::default(),
        }
    }

    #[must_use]
    pub fn with_translations_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        let dir = dir.into();
        self.translations =
            TranslationCatalog::load_for_config(&dir, &self.config.general.language);
        self.translations_dir = Some(dir);
        self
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
                let dock_spec = PanelKind::Dock.default_spec(&self.config);
                let hidden_offset = -(dock_spec.size.1 as i32 + dock_spec.margin.2);
                let margin_bottom = if overlaps {
                    hidden_offset
                } else {
                    dock_spec.margin.2
                };
                vec![
                    BridgeCommand::UpdateGeometry {
                        id: PanelKind::Dock.surface_id(),
                        size: dock_spec.size,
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
            ShellMsg::SelectDashboardTab(idx) => {
                self.dashboard.active_tab = DashboardTab::from_index(idx);
                vec![BridgeCommand::RequestRedraw(
                    PanelKind::Dashboard.surface_id(),
                )]
            }
            ShellMsg::ConfigReloaded(cfg) => {
                self.theme = UiTheme::from_config(self.theme.scheme.clone(), &cfg);
                if cfg.general.language != self.config.general.language
                    && let Some(dir) = &self.translations_dir
                {
                    self.translations =
                        TranslationCatalog::load_for_config(dir, &cfg.general.language);
                }
                self.drawer_registry.register(drawer_descriptor(&cfg));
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

    fn screen_ctx(&self, screen_w: f32, screen_h: f32) -> RegistryScreenContext {
        let t = &self.theme.tokens;
        RegistryScreenContext {
            win_width: screen_w,
            win_height: screen_h,
            left_margin: self.config.border.thickness as f32,
            right_margin: self.config.border.thickness as f32,
            top_margin: t.bar_inner_width,
            bottom_margin: self.config.border.thickness as f32,
            border_thickness: self.config.border.thickness as f32,
            clamped_border_thickness: self.config.border.thickness as f32,
            bar_position: self.config.bar.position.clone(),
            bar_clamped_thickness: t.bar_inner_width,
            bar_island_margin: 0.0,
            bar_is_island: false,
            drag_mask_padding: 0.0,
            overview_hover_top_left: true,
            overview_hover_thickness: t.padding_small,
            focus_grab_active: false,
            open_dialogs: 0,
            has_fullscreen: false,
            actual_fullscreen: false,
            show_over_fullscreen: false,
            osd_active: false,
            context_popout_open: false,
        }
    }

    /// Computes `BlobGroupUniforms` for all registered drawers on the primary screen.
    #[must_use]
    pub fn dashboard_blob_uniforms(&self, screen_w: f32, screen_h: f32) -> BlobGroupUniforms {
        let ctx = self.screen_ctx(screen_w, screen_h);
        self.drawer_registry.to_blob_uniforms(
            "default",
            &ctx,
            self.theme.surface(),
            self.config.border.smoothing as f32,
            BlobInvertedRectSpec {
                enabled: true,
                border_left: ctx.border_thickness,
                border_right: ctx.border_thickness,
                border_top: ctx.top_margin,
                border_bottom: ctx.border_thickness,
                border_rounding: self.config.border.rounding as f32,
                ..Default::default()
            },
        )
    }

    /// Computes compositor `BlurRect`s for all open registered drawers.
    #[must_use]
    pub fn drawer_blur_rects(&self, screen_w: f32, screen_h: f32) -> Vec<BlurRect> {
        let ctx = self.screen_ctx(screen_w, screen_h);
        self.drawer_registry.solve_blur_rects("default", &ctx)
    }

    /// Computes descriptor-driven exclusion zones and usable area for the primary screen.
    #[must_use]
    pub fn drawer_exclusions(&self, screen_w: f32, screen_h: f32) -> ExclusionsState {
        let ctx = self.screen_ctx(screen_w, screen_h);
        self.drawer_registry.solve_exclusions("default", &ctx)
    }

    fn sync_dashboard_registry(&mut self, open: bool) {
        self.drawer_registry
            .set_open("default", DrawerId::Dashboard, open);
        let spec = PanelKind::Dashboard.default_spec(&self.config);
        if let Some(st) = self
            .drawer_registry
            .state_mut("default", DrawerId::Dashboard)
        {
            st.region = PanelRegion {
                x: 0.0,
                y: 0.0,
                width: spec.size.0 as f32,
                height: spec.size.1 as f32,
                non_anim_width: spec.size.0 as f32,
                non_anim_height: spec.size.1 as f32,
                offset_scale: if open { 0.0 } else { 1.0 },
                visible: open,
                radius: self.theme.tokens.rounding_extra_large,
                deform_scale: 0.1,
            };
        }
    }

    fn open_panel(&mut self, panel: PanelKind) -> Vec<BridgeCommand> {
        if !self.open_panels.insert(panel) {
            return vec![BridgeCommand::RequestRedraw(panel.surface_id())];
        }
        let mut cmds = vec![BridgeCommand::CreateSurface(
            panel.default_spec(&self.config),
        )];
        if panel == PanelKind::Dashboard {
            self.sync_dashboard_registry(true);
            let blurs = self.drawer_blur_rects(1920.0, 1080.0);
            cmds.push(BridgeCommand::UpdateBlur {
                id: panel.surface_id(),
                regions: blurs,
                visible: true,
            });
        }
        cmds
    }

    fn close_panel(&mut self, panel: PanelKind) -> Vec<BridgeCommand> {
        if !self.open_panels.remove(&panel) {
            return Vec::new();
        }
        if panel == PanelKind::Dashboard {
            self.sync_dashboard_registry(false);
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
