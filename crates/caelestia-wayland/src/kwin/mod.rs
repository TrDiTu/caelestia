//! KWin Plasma Wayland client (`window_management` @ v16, `virtual_desktop` @ v2, `screencast`, `lockscreen_overlay`).

#![forbid(unsafe_code)]

pub mod desktops;
pub mod lockscreen;
pub mod screencast;
pub mod windows;

use std::sync::{Arc, Mutex};

use wayland_client::protocol::{wl_compositor, wl_output, wl_registry, wl_surface};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};
use wayland_protocols_plasma::lockscreen_overlay::v1::client::kde_lockscreen_overlay_v1::KdeLockscreenOverlayV1;
use wayland_protocols_plasma::plasma_virtual_desktop::client::{
    org_kde_plasma_virtual_desktop::OrgKdePlasmaVirtualDesktop,
    org_kde_plasma_virtual_desktop_management::{self, OrgKdePlasmaVirtualDesktopManagement},
};
use wayland_protocols_plasma::plasma_window_management::client::{
    org_kde_plasma_window::{self, OrgKdePlasmaWindow},
    org_kde_plasma_window_management::{self, OrgKdePlasmaWindowManagement},
};
use wayland_protocols_plasma::screencast::v1::client::{
    zkde_screencast_stream_unstable_v1::{self, ZkdeScreencastStreamUnstableV1},
    zkde_screencast_unstable_v1::{self, ZkdeScreencastUnstableV1},
};

use crate::BridgeError;
use desktops::{VirtualDesktopInfo, VirtualDesktopStore};
use screencast::ScreencastStreamHandle;
use windows::{LogicalRect, PlasmaWindowInfo, PlasmaWindowStore};

#[derive(Debug, Default)]
struct StreamSlot {
    node_id: Option<u32>,
    closed: bool,
}

pub struct KWinWaylandState {
    pub compositor: Option<wl_compositor::WlCompositor>,
    pub outputs: Vec<wl_output::WlOutput>,
    pub window_mgr: Option<OrgKdePlasmaWindowManagement>,
    pub desktop_mgr: Option<OrgKdePlasmaVirtualDesktopManagement>,
    pub screencast: Option<ZkdeScreencastUnstableV1>,
    pub lockscreen_overlay: Option<KdeLockscreenOverlayV1>,
    pub windows: PlasmaWindowStore,
    pub desktops: VirtualDesktopStore,
}

impl KWinWaylandState {
    fn new() -> Self {
        Self {
            compositor: None,
            outputs: Vec::new(),
            window_mgr: None,
            desktop_mgr: None,
            screencast: None,
            lockscreen_overlay: None,
            windows: PlasmaWindowStore::new(),
            desktops: VirtualDesktopStore::new(),
        }
    }
}

impl Dispatch<wl_registry::WlRegistry, ()> for KWinWaylandState {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _data: &(),
        _conn: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
        {
            match interface.as_str() {
                "wl_compositor" => {
                    state.compositor = Some(registry.bind(name, version.min(6), qh, ()));
                }
                "wl_output" => {
                    state
                        .outputs
                        .push(registry.bind(name, version.min(4), qh, ()));
                }
                "org_kde_plasma_window_management" => {
                    state.window_mgr = Some(registry.bind(name, version.min(16), qh, ()));
                }
                "org_kde_plasma_virtual_desktop_management" => {
                    state.desktop_mgr = Some(registry.bind(name, version.min(2), qh, ()));
                }
                "zkde_screencast_unstable_v1" => {
                    state.screencast = Some(registry.bind(name, version.min(5), qh, ()));
                }
                "kde_lockscreen_overlay_v1" => {
                    state.lockscreen_overlay = Some(registry.bind(name, version.min(1), qh, ()));
                }
                _ => {}
            }
        }
    }
}

impl Dispatch<OrgKdePlasmaWindowManagement, ()> for KWinWaylandState {
    fn event(
        state: &mut Self,
        mgr: &OrgKdePlasmaWindowManagement,
        event: org_kde_plasma_window_management::Event,
        _data: &(),
        _conn: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let org_kde_plasma_window_management::Event::WindowWithUuid { id, uuid } = event {
            let handle = mgr.get_window_by_uuid(uuid.clone(), qh, uuid.clone());
            state
                .windows
                .insert(PlasmaWindowInfo::from_uuid(id, uuid, handle));
        }
    }
}

impl Dispatch<OrgKdePlasmaWindow, String> for KWinWaylandState {
    fn event(
        state: &mut Self,
        _win: &OrgKdePlasmaWindow,
        event: org_kde_plasma_window::Event,
        uuid: &String,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        match event {
            org_kde_plasma_window::Event::TitleChanged { title } => {
                if let Some(w) = state.windows.get_mut(uuid) {
                    w.title = title;
                }
            }
            org_kde_plasma_window::Event::AppIdChanged { app_id } => {
                if let Some(w) = state.windows.get_mut(uuid) {
                    w.app_id = app_id;
                }
            }
            org_kde_plasma_window::Event::StateChanged { flags } => {
                if let Some(w) = state.windows.get_mut(uuid) {
                    w.apply_state_flags(flags);
                }
            }
            org_kde_plasma_window::Event::Geometry {
                x,
                y,
                width,
                height,
            } => {
                if let Some(w) = state.windows.get_mut(uuid) {
                    w.geometry = LogicalRect::new(x, y, width as i32, height as i32);
                }
            }
            org_kde_plasma_window::Event::VirtualDesktopEntered { id } => {
                if let Some(w) = state.windows.get_mut(uuid)
                    && !w.virtual_desktops.iter().any(|d| d == &id)
                {
                    w.virtual_desktops.push(id);
                }
            }
            org_kde_plasma_window::Event::VirtualDesktopLeft { is } => {
                if let Some(w) = state.windows.get_mut(uuid) {
                    w.virtual_desktops.retain(|d| d != &is);
                }
            }
            org_kde_plasma_window::Event::Unmapped => {
                state.windows.remove(uuid);
            }
            _ => {}
        }
    }
}

impl Dispatch<OrgKdePlasmaVirtualDesktopManagement, ()> for KWinWaylandState {
    fn event(
        state: &mut Self,
        mgr: &OrgKdePlasmaVirtualDesktopManagement,
        event: org_kde_plasma_virtual_desktop_management::Event,
        _data: &(),
        _conn: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        match event {
            org_kde_plasma_virtual_desktop_management::Event::DesktopCreated {
                desktop_id,
                position,
            } => {
                let handle = mgr.get_virtual_desktop(desktop_id.clone(), qh, desktop_id.clone());
                state.desktops.upsert(desktop_id, position, handle);
            }
            org_kde_plasma_virtual_desktop_management::Event::DesktopRemoved { desktop_id } => {
                state.desktops.remove(&desktop_id);
            }
            _ => {}
        }
    }
}

impl Dispatch<OrgKdePlasmaVirtualDesktop, String> for KWinWaylandState {
    fn event(
        state: &mut Self,
        _desktop: &OrgKdePlasmaVirtualDesktop,
        event: wayland_protocols_plasma::plasma_virtual_desktop::client::org_kde_plasma_virtual_desktop::Event,
        id: &String,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        use wayland_protocols_plasma::plasma_virtual_desktop::client::org_kde_plasma_virtual_desktop::Event;
        match event {
            Event::Activated => state.desktops.set_active(id),
            Event::Name { name } => {
                if let Some(d) = state.desktops.get_mut(id) {
                    d.name = name;
                }
            }
            _ => {}
        }
    }
}

impl Dispatch<ZkdeScreencastStreamUnstableV1, Arc<Mutex<StreamSlot>>> for KWinWaylandState {
    fn event(
        _state: &mut Self,
        _stream: &ZkdeScreencastStreamUnstableV1,
        event: zkde_screencast_stream_unstable_v1::Event,
        slot: &Arc<Mutex<StreamSlot>>,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        if let Ok(mut guard) = slot.lock() {
            match event {
                zkde_screencast_stream_unstable_v1::Event::Created { node } => {
                    guard.node_id = Some(node);
                }
                zkde_screencast_stream_unstable_v1::Event::Closed => {
                    guard.closed = true;
                }
                _ => {}
            }
        }
    }
}

delegate_noop!(KWinWaylandState: ignore wl_compositor::WlCompositor);
delegate_noop!(KWinWaylandState: ignore wl_surface::WlSurface);
delegate_noop!(KWinWaylandState: ignore wl_output::WlOutput);
delegate_noop!(KWinWaylandState: ignore ZkdeScreencastUnstableV1);
delegate_noop!(KWinWaylandState: ignore KdeLockscreenOverlayV1);

/// High-level KWin Plasma Wayland client.
pub struct KWinWaylandClient {
    _conn: Connection,
    queue: EventQueue<KWinWaylandState>,
    state: KWinWaylandState,
}

impl KWinWaylandClient {
    /// Connects to Wayland, binds KWin globals, and syncs initial windows and desktops.
    pub fn connect_and_sync() -> Result<Self, BridgeError> {
        let conn = Connection::connect_to_env()?;
        let display = conn.display();
        let mut queue = conn.new_event_queue();
        let qh = queue.handle();
        let mut state = KWinWaylandState::new();
        let _registry = display.get_registry(&qh, ());

        queue
            .roundtrip(&mut state)
            .map_err(|e| BridgeError::WaylandInsert(e.to_string()))?;
        queue
            .roundtrip(&mut state)
            .map_err(|e| BridgeError::WaylandInsert(e.to_string()))?;

        Ok(Self {
            _conn: conn,
            queue,
            state,
        })
    }

    pub fn roundtrip(&mut self) -> Result<(), BridgeError> {
        self.queue
            .roundtrip(&mut self.state)
            .map_err(|e| BridgeError::WaylandInsert(e.to_string()))?;
        Ok(())
    }

    #[must_use]
    pub fn windows(&self) -> Vec<&PlasmaWindowInfo> {
        self.state.windows.list()
    }

    #[must_use]
    pub fn active_window(&self) -> Option<&PlasmaWindowInfo> {
        self.state.windows.active_window()
    }

    #[must_use]
    pub fn desktops(&self) -> Vec<&VirtualDesktopInfo> {
        self.state.desktops.ordered()
    }

    #[must_use]
    pub fn current_desktop(&self) -> Option<&VirtualDesktopInfo> {
        self.state.desktops.current()
    }

    #[must_use]
    pub fn has_window_overlapping(&self, rect: LogicalRect, desktop_id: Option<&str>) -> bool {
        self.state.windows.has_window_overlapping(rect, desktop_id)
    }

    #[must_use]
    pub fn has_lockscreen_overlay(&self) -> bool {
        self.state.lockscreen_overlay.is_some()
    }

    /// Creates a `wl_surface` and marks it allowed over KDE's lockscreen if the protocol is present.
    pub fn probe_lockscreen_overlay_surface(&mut self) -> Result<bool, BridgeError> {
        let (Some(compositor), Some(overlay)) = (
            self.state.compositor.as_ref(),
            self.state.lockscreen_overlay.as_ref(),
        ) else {
            return Ok(false);
        };
        let qh = self.queue.handle();
        let wl_surface = compositor.create_surface(&qh, ());
        lockscreen::allow_lockscreen_overlay(overlay, &wl_surface);
        self.roundtrip()?;
        wl_surface.destroy();
        self.roundtrip()?;
        Ok(true)
    }

    /// Starts a `zkde_screencast_unstable_v1` output stream and returns a handle that closes on drop.
    pub fn stream_primary_output(&mut self) -> Result<Option<ScreencastStreamHandle>, BridgeError> {
        let (Some(sc), Some(out)) = (self.state.screencast.as_ref(), self.state.outputs.first())
        else {
            return Ok(None);
        };
        let slot = Arc::new(Mutex::new(StreamSlot::default()));
        let qh = self.queue.handle();
        let stream = sc.stream_output(
            out,
            zkde_screencast_unstable_v1::Pointer::Hidden.into(),
            &qh,
            Arc::clone(&slot),
        );
        let mut handle = ScreencastStreamHandle::new(stream);
        self.roundtrip()?;
        if let Ok(guard) = slot.lock() {
            handle.node_id = guard.node_id;
            handle.closed = guard.closed;
        }
        Ok(Some(handle))
    }
}
