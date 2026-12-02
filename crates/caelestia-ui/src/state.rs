//! Deterministic Elm/MVU shell state machine and lazy surface lifecycle commands.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::Instant;

use caelestia_config::TranslationCatalog;
use caelestia_config::schema::{BorderConfig, ConfigRoot};
use caelestia_config::theme::{AnimPreset, Scheme};
use caelestia_core::appdb::AppDb;
use caelestia_core::dbus::notifications::NotificationStore;
use caelestia_core::ipc::{IpcRequest, IpcResponse};
use caelestia_wayland::{
    Anchor, BlurRect, BridgeCommand, KeyboardInteractivity, Layer, LayerSurfaceSpec, OutputTarget,
    SurfaceId,
};

use crate::components::motion::{AnimKey, MotionEngine};
use crate::drawers::{
    BlobInvertedRectSpec, DrawerId, DrawerRegistry, ExclusionsState, InputMaskMode,
    RegistryScreenContext,
};
use crate::shaders::BlobGroupUniforms;
use crate::surfaces::dashboard::{
    DashboardState, DashboardTab, dashboard_panel_size, drawer_descriptor, enabled_tabs,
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
    Drawers,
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
            Self::Drawers => SurfaceId(7),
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
            "drawers" => Some(Self::Drawers),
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
            Self::Dashboard => {
                let (w, h) = dashboard_panel_size(&tokens);
                LayerSurfaceSpec {
                    id: self.surface_id(),
                    output: OutputTarget::Auto,
                    layer: Layer::Overlay,
                    anchor: Anchor::TOP,
                    size: (w.round() as u32, h.round() as u32),
                    exclusive_zone: 0,
                    margin: (bar_t as i32 + config.border.clamped_thickness(), 0, 0, 0),
                    keyboard_interactivity: KeyboardInteractivity::OnDemand,
                    namespace: "caelestia-dashboard".to_string(),
                    visible: true,
                    blur_regions: Vec::new(),
                    input_regions: None,
                }
            }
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
            Self::Drawers => LayerSurfaceSpec {
                id: self.surface_id(),
                output: OutputTarget::Auto,
                layer: Layer::Top,
                anchor: Anchor::TOP | Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT,
                size: (0, 0),
                exclusive_zone: -1,
                margin: (0, 0, 0, 0),
                keyboard_interactivity: KeyboardInteractivity::None,
                namespace: "caelestia-drawers".to_string(),
                visible: true,
                blur_regions: Vec::new(),
                input_regions: Some(Vec::new()),
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScreenMetrics {
    pub width: f32,
    pub height: f32,
    pub scale: i32,
    pub actual_fullscreen: bool,
}

impl Default for ScreenMetrics {
    fn default() -> Self {
        Self {
            width: 1920.0,
            height: 1080.0,
            scale: 1,
            actual_fullscreen: false,
        }
    }
}

#[derive(Debug, Clone, Default)]
struct DrawersSurfaceCache {
    input_mask: Option<InputMaskMode>,
    blur_rects: Vec<BlurRect>,
    layer: Option<Layer>,
    keyboard: Option<KeyboardInteractivity>,
}

#[derive(Debug, Clone)]
pub enum ShellMsg {
    OpenPanel(PanelKind),
    ClosePanel(PanelKind),
    TogglePanel(PanelKind),
    DockOverlapChanged(bool),
    OsdTriggered {
        kind: String,
        value: f32,
    },
    SelectDashboardTab(usize),
    OutputConfigured {
        screen: String,
        width: f32,
        height: f32,
        scale: i32,
    },
    PointerMotion {
        screen: String,
        pos: (f32, f32),
    },
    PointerPress {
        screen: String,
        pos: (f32, f32),
        button: u32,
    },
    PointerRelease {
        screen: String,
        pos: (f32, f32),
        button: u32,
    },
    PointerLeave {
        screen: String,
    },
    FullscreenChanged {
        screen: String,
        actual_fullscreen: bool,
    },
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
    pub screens: HashMap<String, ScreenMetrics>,
    pub motion: MotionEngine,
    last_frame_at: Option<Instant>,
    animating_drawers: bool,
    drawers_cache: HashMap<String, DrawersSurfaceCache>,
}

impl ShellState {
    #[must_use]
    pub fn new(config: ConfigRoot, scheme: Scheme) -> Self {
        let theme = UiTheme::from_config(scheme, &config);
        let mut open_panels = HashSet::new();
        open_panels.insert(PanelKind::Bar);
        open_panels.insert(PanelKind::Drawers);
        if config.dock_panel.enabled {
            open_panels.insert(PanelKind::Dock);
        }
        let max_notifs = config.notifs.max_notifs.max(1);
        let mut drawer_registry = DrawerRegistry::new();
        drawer_registry.register(drawer_descriptor(&config));
        drawer_registry.ensure_screen("default");
        let mut screens = HashMap::new();
        screens.insert("default".to_string(), ScreenMetrics::default());

        let mut state = Self {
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
            screens,
            motion: MotionEngine::new(),
            last_frame_at: None,
            animating_drawers: false,
            drawers_cache: HashMap::new(),
        };
        state.sync_dashboard_registry("default", false);
        let _ = state.sync_drawers_surface("default");
        state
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
        let ctx = self.screen_ctx_for("default");
        self.open_panels
            .iter()
            .map(|p| {
                let mut spec = p.default_spec(&self.config);
                if *p == PanelKind::Drawers {
                    spec.layer = self.drawer_registry.target_layer("default", &ctx);
                    spec.keyboard_interactivity =
                        self.drawer_registry.keyboard_interactivity("default");
                    spec.blur_regions = self.drawer_registry.solve_blur_rects("default", &ctx);
                    spec.input_regions =
                        match self.drawer_registry.solve_input_mask("default", &ctx) {
                            InputMaskMode::FullScreen => None,
                            InputMaskMode::Empty => Some(Vec::new()),
                            InputMaskMode::Regions(r) => Some(r),
                        };
                }
                spec
            })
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
                    PanelKind::Drawers.surface_id(),
                )]
            }
            ShellMsg::OutputConfigured {
                screen,
                width,
                height,
                scale,
            } => {
                let entry = self.screens.entry(screen.clone()).or_default();
                let changed = (entry.width - width).abs() > 0.5
                    || (entry.height - height).abs() > 0.5
                    || entry.scale != scale;
                entry.width = width.max(1.0);
                entry.height = height.max(1.0);
                entry.scale = scale.max(1);
                if !changed {
                    return Vec::new();
                }
                self.drawer_registry.ensure_screen(&screen);
                let dash_open = self
                    .drawer_registry
                    .state(&screen, DrawerId::Dashboard)
                    .is_some_and(|s| s.open);
                self.sync_dashboard_registry(&screen, dash_open);
                let mut cmds = self.sync_drawers_surface(&screen);
                if dash_open {
                    cmds.push(BridgeCommand::RequestRedraw(
                        PanelKind::Drawers.surface_id(),
                    ));
                }
                cmds
            }
            ShellMsg::PointerMotion { screen, pos } => {
                let ctx = self.screen_ctx_for(&screen);
                let changes = self.drawer_registry.on_pointer_motion(&screen, &ctx, pos);
                self.apply_drawer_changes(&screen, changes, false)
            }
            ShellMsg::PointerPress { screen, pos, .. } => {
                let ctx = self.screen_ctx_for(&screen);
                let changes = self.drawer_registry.on_pointer_press(&screen, &ctx, pos);
                self.apply_drawer_changes(&screen, changes, false)
            }
            ShellMsg::PointerRelease { screen, .. } => {
                self.drawer_registry.on_pointer_release(&screen);
                Vec::new()
            }
            ShellMsg::PointerLeave { screen } => {
                let changes = self.drawer_registry.on_pointer_leave(&screen);
                self.apply_drawer_changes(&screen, changes, false)
            }
            ShellMsg::FullscreenChanged {
                screen,
                actual_fullscreen,
            } => {
                let entry = self.screens.entry(screen.clone()).or_default();
                if entry.actual_fullscreen == actual_fullscreen {
                    return Vec::new();
                }
                entry.actual_fullscreen = actual_fullscreen;
                self.drawer_registry
                    .set_fullscreen(&screen, actual_fullscreen);
                let dash_open = self
                    .drawer_registry
                    .state(&screen, DrawerId::Dashboard)
                    .is_some_and(|s| s.open);
                if dash_open {
                    self.open_panels.insert(PanelKind::Dashboard);
                } else {
                    self.open_panels.remove(&PanelKind::Dashboard);
                }
                self.sync_dashboard_registry(&screen, dash_open);
                let mut cmds = self.sync_drawers_surface(&screen);
                cmds.push(BridgeCommand::RequestRedraw(
                    PanelKind::Drawers.surface_id(),
                ));
                cmds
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
                let enabled = enabled_tabs(&cfg.dashboard);
                if let Some((first_tab, _)) = enabled.first()
                    && !enabled.iter().any(|(t, _)| *t == self.dashboard.active_tab)
                {
                    self.dashboard.active_tab = *first_tab;
                }
                if !cfg.dashboard.enabled {
                    self.drawer_registry
                        .set_open("default", DrawerId::Dashboard, false);
                    self.open_panels.remove(&PanelKind::Dashboard);
                }
                self.config = *cfg;
                let dash_open = self
                    .drawer_registry
                    .state("default", DrawerId::Dashboard)
                    .is_some_and(|s| s.open);
                self.sync_dashboard_registry("default", dash_open);
                let mut cmds = self.sync_drawers_surface("default");
                for p in &self.open_panels {
                    cmds.push(BridgeCommand::RequestRedraw(p.surface_id()));
                }
                cmds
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

    /// Builds [`RegistryScreenContext`] strictly from `ConfigRoot`, [`UiTheme`], and tracked output metrics.
    #[must_use]
    pub fn screen_ctx_for(&self, screen_name: &str) -> RegistryScreenContext {
        let t = &self.theme.tokens;
        let metrics = self.screens.get(screen_name).copied().unwrap_or_default();
        let bar_is_island = self.config.appearance.islands || self.config.bar.islands;
        let min_border = BorderConfig::min_thickness() as f32;
        let clamped_border = if bar_is_island {
            0.0
        } else {
            self.config.border.clamped_thickness() as f32
        };
        let border_thickness = if bar_is_island {
            0.0
        } else {
            (self.config.border.thickness as f32).max(0.0)
        };
        let bar_clamped = (t.bar_inner_width * self.config.bar.scale as f32)
            .round()
            .max(t.bar_inner_width);
        let bar_island_margin = if bar_is_island { t.spacing_small } else { 0.0 };
        let edge_margin = |edge: &str| -> f32 {
            if self.config.bar.enabled && self.config.bar.position == edge {
                bar_clamped + bar_island_margin
            } else {
                clamped_border
            }
        };
        let overview_hover_thickness = self
            .config
            .overview
            .fields
            .get("hover_thickness")
            .and_then(|v| v.as_float().or_else(|| v.as_integer().map(|i| i as f64)))
            .map_or(clamped_border, |v| (v as f32).max(0.0));
        let overview_hover_top_left = self
            .config
            .overview
            .fields
            .get("hover_top_left")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        let actual_fullscreen = metrics.actual_fullscreen;
        let has_fullscreen =
            actual_fullscreen && !self.drawer_registry.transient_overlay_open(screen_name);

        RegistryScreenContext {
            win_width: metrics.width,
            win_height: metrics.height,
            left_margin: edge_margin("left"),
            right_margin: edge_margin("right"),
            top_margin: edge_margin("top"),
            bottom_margin: edge_margin("bottom"),
            border_thickness,
            clamped_border_thickness: clamped_border,
            min_border_thickness: min_border,
            panel_rounding: t.rounding_large,
            side_column_gap: t.spacing_large,
            bar_position: self.config.bar.position.clone(),
            bar_clamped_thickness: bar_clamped,
            bar_island_margin,
            bar_is_island,
            drag_mask_padding: 0.0,
            overview_hover_top_left,
            overview_hover_thickness,
            focus_grab_active: false,
            open_dialogs: 0,
            has_fullscreen,
            actual_fullscreen,
            show_over_fullscreen: self.config.general.show_over_fullscreen,
            osd_active: self.open_panels.contains(&PanelKind::Osd),
            context_popout_open: false,
        }
    }

    fn screen_ctx(&self, screen_w: f32, screen_h: f32) -> RegistryScreenContext {
        let mut ctx = self.screen_ctx_for("default");
        ctx.win_width = screen_w;
        ctx.win_height = screen_h;
        ctx
    }

    fn blob_uniforms_with_ctx(
        &self,
        screen_name: &str,
        ctx: &RegistryScreenContext,
    ) -> BlobGroupUniforms {
        let mut surface = self.theme.surface();
        if self.config.appearance.transparency.enabled {
            let base = self.config.appearance.transparency.base;
            if base.is_finite() {
                surface.a = (base as f32).clamp(0.0, 1.0);
            }
        }
        let border_enabled = !ctx.has_fullscreen && !ctx.bar_is_island;
        self.drawer_registry.to_blob_uniforms(
            screen_name,
            ctx,
            surface,
            self.config.border.smoothing as f32,
            BlobInvertedRectSpec {
                enabled: border_enabled,
                border_left: ctx.left_margin,
                border_right: ctx.right_margin,
                border_top: ctx.top_margin,
                border_bottom: ctx.bottom_margin,
                border_rounding: if border_enabled {
                    self.config.border.rounding as f32
                } else {
                    0.0
                },
                ..Default::default()
            },
        )
    }

    /// Computes [`BlobGroupUniforms`] for `screen_name` using tracked output dimensions.
    #[must_use]
    pub fn drawers_blob_uniforms(&self, screen_name: &str) -> BlobGroupUniforms {
        let ctx = self.screen_ctx_for(screen_name);
        self.blob_uniforms_with_ctx(screen_name, &ctx)
    }

    /// Computes `BlobGroupUniforms` for all registered drawers on the primary screen.
    #[must_use]
    pub fn dashboard_blob_uniforms(&self, screen_w: f32, screen_h: f32) -> BlobGroupUniforms {
        let ctx = self.screen_ctx(screen_w, screen_h);
        self.blob_uniforms_with_ctx("default", &ctx)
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

    fn sync_dashboard_registry(&mut self, screen_name: &str, open: bool) {
        self.drawer_registry
            .set_open(screen_name, DrawerId::Dashboard, open);
        let ctx = self.screen_ctx_for(screen_name);
        let size = dashboard_panel_size(&self.theme.tokens);
        let key = AnimKey::DrawerOffset(DrawerId::Dashboard, screen_name.to_string());
        let initial = self
            .drawer_registry
            .state(screen_name, DrawerId::Dashboard)
            .map_or(if open { 0.0 } else { 1.0 }, |s| s.region.offset_scale);
        let target = if open { 0.0 } else { 1.0 };
        let offset = self.motion.set_scalar_target(
            key,
            initial,
            target,
            &self.theme.tokens.motion,
            AnimPreset::DefaultSpatial,
        );
        let region = self.drawer_registry.solve_panel_region_at_offset(
            screen_name,
            DrawerId::Dashboard,
            &ctx,
            offset,
            size,
        );
        if let Some(st) = self
            .drawer_registry
            .state_mut(screen_name, DrawerId::Dashboard)
        {
            st.region = region;
            if !self.motion.has_active() {
                st.inv_deform = [1.0, 0.0, 0.0, 1.0];
            }
        }
    }

    /// Advances active animations and returns compositor commands (`SetAnimationActive`, `UpdateBlur`, `RequestRedraw`).
    pub fn tick_animations(&mut self, now: Instant) -> Vec<BridgeCommand> {
        let dt_s = self
            .last_frame_at
            .replace(now)
            .map_or(1.0 / 60.0, |prev| (now - prev).as_secs_f32())
            .clamp(0.0005, 0.05);
        let step = self.motion.advance(dt_s);

        let screen_names: Vec<String> = self.screens.keys().cloned().collect();
        let mut cmds = Vec::new();
        for screen in screen_names {
            let key = AnimKey::DrawerOffset(DrawerId::Dashboard, screen.clone());
            if let Some(offset) = self.motion.get_scalar(&key) {
                let ctx = self.screen_ctx_for(&screen);
                let size = dashboard_panel_size(&self.theme.tokens);
                let region = self.drawer_registry.solve_panel_region_at_offset(
                    &screen,
                    DrawerId::Dashboard,
                    &ctx,
                    offset,
                    size,
                );
                let inv_deform = self.motion.step_blob_spring(
                    DrawerId::Dashboard,
                    (region.x, region.y),
                    dt_s,
                    region.deform_scale,
                );
                if let Some(st) = self.drawer_registry.state_mut(&screen, DrawerId::Dashboard) {
                    st.region = region;
                    st.inv_deform = inv_deform;
                }
                cmds.extend(self.sync_drawers_surface(&screen));
            }
        }

        let still_active = self.motion.has_active();
        if !still_active {
            self.last_frame_at = None;
        }
        if self.animating_drawers != still_active {
            self.animating_drawers = still_active;
            cmds.push(BridgeCommand::SetAnimationActive {
                id: PanelKind::Drawers.surface_id(),
                active: still_active,
            });
        }
        if step.changed || still_active {
            cmds.push(BridgeCommand::RequestRedraw(
                PanelKind::Drawers.surface_id(),
            ));
        }
        cmds
    }

    fn sync_drawers_surface(&mut self, screen_name: &str) -> Vec<BridgeCommand> {
        let ctx = self.screen_ctx_for(screen_name);
        let mask = self.drawer_registry.solve_input_mask(screen_name, &ctx);
        let blurs = self.drawer_registry.solve_blur_rects(screen_name, &ctx);
        let layer = self.drawer_registry.target_layer(screen_name, &ctx);
        let keyboard = self.drawer_registry.keyboard_interactivity(screen_name);
        let id = PanelKind::Drawers.surface_id();

        let cache = self
            .drawers_cache
            .entry(screen_name.to_string())
            .or_default();
        let mut cmds = Vec::new();
        if cache.input_mask.as_ref() != Some(&mask) {
            let regions = match &mask {
                InputMaskMode::FullScreen => None,
                InputMaskMode::Empty => Some(Vec::new()),
                InputMaskMode::Regions(r) => Some(r.clone()),
            };
            cmds.push(BridgeCommand::UpdateInputRegion { id, regions });
            cache.input_mask = Some(mask);
        }
        if cache.blur_rects != blurs {
            cmds.push(BridgeCommand::UpdateBlur {
                id,
                regions: blurs.clone(),
                visible: true,
            });
            cache.blur_rects = blurs;
        }
        if cache.layer != Some(layer) {
            cmds.push(BridgeCommand::UpdateLayer { id, layer });
            cache.layer = Some(layer);
        }
        if cache.keyboard != Some(keyboard) {
            cmds.push(BridgeCommand::UpdateKeyboardInteractivity {
                id,
                interactivity: keyboard,
            });
            cache.keyboard = Some(keyboard);
        }
        let active = self.motion.has_active();
        if self.animating_drawers != active {
            self.animating_drawers = active;
            if !active {
                self.last_frame_at = None;
            }
            cmds.push(BridgeCommand::SetAnimationActive { id, active });
        }
        cmds
    }

    fn apply_drawer_changes(
        &mut self,
        screen_name: &str,
        changes: Vec<(DrawerId, bool)>,
        from_shortcut: bool,
    ) -> Vec<BridgeCommand> {
        let mut any_changed = false;
        for (id, open) in changes {
            if id == DrawerId::Dashboard {
                if open && !self.config.dashboard.enabled {
                    continue;
                }
                let prev = self
                    .drawer_registry
                    .state(screen_name, DrawerId::Dashboard)
                    .is_some_and(|s| s.open);
                if open {
                    self.open_panels.insert(PanelKind::Dashboard);
                } else {
                    self.open_panels.remove(&PanelKind::Dashboard);
                }
                self.sync_dashboard_registry(screen_name, open);
                if from_shortcut {
                    let ctx = self.screen_ctx_for(screen_name);
                    self.drawer_registry.sync_shortcut_active(
                        screen_name,
                        DrawerId::Dashboard,
                        &ctx,
                        open,
                    );
                }
                if prev != open {
                    any_changed = true;
                }
            }
        }
        let mut cmds = self.sync_drawers_surface(screen_name);
        if any_changed {
            cmds.push(BridgeCommand::RequestRedraw(
                PanelKind::Drawers.surface_id(),
            ));
        }
        cmds
    }

    fn open_panel(&mut self, panel: PanelKind) -> Vec<BridgeCommand> {
        if panel == PanelKind::Dashboard {
            return self.apply_drawer_changes("default", vec![(DrawerId::Dashboard, true)], true);
        }
        if !self.open_panels.insert(panel) {
            return vec![BridgeCommand::RequestRedraw(panel.surface_id())];
        }
        vec![BridgeCommand::CreateSurface(
            panel.default_spec(&self.config),
        )]
    }

    fn close_panel(&mut self, panel: PanelKind) -> Vec<BridgeCommand> {
        if panel == PanelKind::Dashboard {
            return self.apply_drawer_changes("default", vec![(DrawerId::Dashboard, false)], true);
        }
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
