//! `calloop` + `sctk` + `iced_wgpu::window::Compositor` runtime loop.

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::ptr::NonNull;
use std::time::Instant;

use calloop::EventLoop;
use calloop_wayland_source::WaylandSource;
use iced_core::keyboard::Modifiers;
use iced_core::renderer::Style;
use iced_core::{Color, Event, Point, Size, clipboard, mouse};
use iced_graphics::compositor::Compositor as _;
use iced_graphics::{Shell, Viewport};
use iced_runtime::user_interface::{self, UserInterface};
use iced_wgpu::window::Compositor;
use iced_wgpu::{Renderer, Settings};
use smithay_client_toolkit::background_effect::{BackgroundEffectHandler, BackgroundEffectState};
use smithay_client_toolkit::compositor::{CompositorHandler, CompositorState, FrameCallbackData};
use smithay_client_toolkit::output::{OutputHandler, OutputState};
use smithay_client_toolkit::registry::{ProvidesRegistryState, RegistryState};
use smithay_client_toolkit::seat::keyboard::{
    KeyEvent, KeyboardHandler, Keysym, Modifiers as SctkMods, RawModifiers,
};
use smithay_client_toolkit::seat::pointer::{PointerEvent, PointerEventKind, PointerHandler};
use smithay_client_toolkit::seat::{Capability, SeatHandler, SeatState};
use smithay_client_toolkit::shell::WaylandSurface;
use smithay_client_toolkit::shell::wlr_layer::{
    Anchor, LayerShell, LayerShellHandler, LayerSurface, LayerSurfaceConfigure,
};
use smithay_client_toolkit::{delegate_dispatch2, delegate_registry, registry_handlers};
use wayland_client::globals::registry_queue_init;
use wayland_client::protocol::{wl_keyboard, wl_output, wl_pointer, wl_seat, wl_surface};
use wayland_client::{Connection, Proxy, QueueHandle};
use wayland_protocols::ext::background_effect::v1::client::ext_background_effect_surface_v1::ExtBackgroundEffectSurfaceV1;

use crate::events::BridgeHandle;
use crate::input::{translate_key_event, translate_modifiers, translate_pointer_event};
use crate::surface::{
    LayerSurfaceSpec, OutputTarget, SurfaceId, apply_blur_regions, apply_input_regions,
};
use crate::wsi::{WaylandSurfaceHandle, ensure_mangohud_disabled};
use crate::{BridgeCommand, BridgeError, PointerEventSnapshot, ShellProgram};

struct SurfaceEntry {
    // Drop `wgpu_surface` and `renderer` BEFORE `layer_surface` (`wl_surface`)
    // and `blur_surface` to prevent Vulkan WSI use-after-free on teardown.
    wgpu_surface: Option<wgpu::Surface<'static>>,
    renderer: Option<Renderer>,
    blur_surface: Option<ExtBackgroundEffectSurfaceV1>,
    spec: LayerSurfaceSpec,
    layer_surface: LayerSurface,
    cache: Option<user_interface::Cache>,
    viewport: Option<Viewport>,
    logical_size: Size<u32>,
    scale_factor: u32,
    events: Vec<Event>,
    cursor: mouse::Cursor,
    dirty: bool,
    configured: bool,
    animating: bool,
    pending_frame_callback: bool,
}

impl SurfaceEntry {
    fn new(spec: LayerSurfaceSpec, layer_surface: LayerSurface) -> Self {
        Self {
            spec,
            layer_surface,
            wgpu_surface: None,
            renderer: None,
            cache: Some(user_interface::Cache::new()),
            viewport: None,
            blur_surface: None,
            logical_size: Size::new(0, 0),
            scale_factor: 1,
            events: Vec::new(),
            cursor: mouse::Cursor::Unavailable,
            dirty: false,
            configured: false,
            animating: false,
            pending_frame_callback: false,
        }
    }
}

struct BridgeState<P: ShellProgram> {
    conn: Connection,
    qh: QueueHandle<Self>,
    registry_state: RegistryState,
    compositor_state: CompositorState,
    output_state: OutputState,
    seat_state: SeatState,
    layer_shell: LayerShell,
    bg_effect: BackgroundEffectState,
    pointer: Option<wl_pointer::WlPointer>,
    keyboard: Option<wl_keyboard::WlKeyboard>,
    pointer_surface_id: Option<SurfaceId>,
    keyboard_surface_id: Option<SurfaceId>,
    modifiers: Modifiers,
    compositor: Option<Compositor>,
    surfaces: HashMap<SurfaceId, SurfaceEntry>,
    wl_id_to_surface: HashMap<u32, SurfaceId>,
    program: P,
    should_exit: bool,
}

impl<P: ShellProgram + 'static> BridgeState<P> {
    fn surface_id_for_wl(&self, surface: &wl_surface::WlSurface) -> Option<SurfaceId> {
        self.wl_id_to_surface
            .get(&surface.id().protocol_id())
            .copied()
    }

    fn resolve_output(&self, target: &OutputTarget) -> Option<wl_output::WlOutput> {
        match target {
            OutputTarget::Auto => None,
            OutputTarget::Named(name) => self.output_state.outputs().find(|out| {
                self.output_state
                    .info(out)
                    .and_then(|info| info.name.as_deref().map(|n| n == name))
                    .unwrap_or(false)
            }),
        }
    }

    fn spawn_surface(&mut self, spec: LayerSurfaceSpec) {
        let wl_surface = self.compositor_state.create_surface(&self.qh);
        let output = self.resolve_output(&spec.output);
        let layer_surface = self.layer_shell.create_layer_surface(
            &self.qh,
            wl_surface.clone(),
            spec.layer,
            Some(spec.namespace.clone()),
            output.as_ref(),
        );
        layer_surface.set_anchor(spec.anchor);
        layer_surface.set_size(spec.size.0, spec.size.1);
        layer_surface.set_exclusive_zone(spec.exclusive_zone);
        layer_surface.set_margin(spec.margin.0, spec.margin.1, spec.margin.2, spec.margin.3);
        layer_surface.set_keyboard_interactivity(spec.keyboard_interactivity);
        if spec.input_regions.is_some() {
            apply_input_regions(
                &self.compositor_state,
                layer_surface.wl_surface(),
                spec.input_regions.as_deref(),
            );
        }
        layer_surface.commit();

        let id = spec.id;
        let proto_id = wl_surface.id().protocol_id();
        self.wl_id_to_surface.insert(proto_id, id);
        self.surfaces
            .insert(id, SurfaceEntry::new(spec, layer_surface));
    }

    fn apply_commands(&mut self, commands: Vec<BridgeCommand>) {
        for cmd in commands {
            match cmd {
                BridgeCommand::CreateSurface(spec) => self.spawn_surface(spec),
                BridgeCommand::UpdateBlur {
                    id,
                    regions,
                    visible,
                } => {
                    if let Some(entry) = self.surfaces.get_mut(&id) {
                        entry.spec.blur_regions = regions;
                        entry.spec.visible = visible;
                        apply_blur_regions(
                            &self.compositor_state,
                            &self.bg_effect,
                            &mut entry.blur_surface,
                            entry.layer_surface.wl_surface(),
                            &entry.spec.blur_regions,
                            entry.spec.visible,
                            &self.qh,
                        );
                        entry.layer_surface.commit();
                        entry.dirty = true;
                    }
                }
                BridgeCommand::UpdateInputRegion { id, regions } => {
                    if let Some(entry) = self.surfaces.get_mut(&id) {
                        entry.spec.input_regions = regions;
                        apply_input_regions(
                            &self.compositor_state,
                            entry.layer_surface.wl_surface(),
                            entry.spec.input_regions.as_deref(),
                        );
                        entry.layer_surface.commit();
                    }
                }
                BridgeCommand::UpdateLayer { id, layer } => {
                    if let Some(entry) = self.surfaces.get_mut(&id)
                        && entry.spec.layer != layer
                    {
                        entry.spec.layer = layer;
                        entry.layer_surface.set_layer(layer);
                        entry.layer_surface.commit();
                    }
                }
                BridgeCommand::UpdateKeyboardInteractivity { id, interactivity } => {
                    if let Some(entry) = self.surfaces.get_mut(&id)
                        && entry.spec.keyboard_interactivity != interactivity
                    {
                        entry.spec.keyboard_interactivity = interactivity;
                        entry
                            .layer_surface
                            .set_keyboard_interactivity(interactivity);
                        entry.layer_surface.commit();
                    }
                }
                BridgeCommand::UpdateGeometry {
                    id,
                    size,
                    margin,
                    exclusive_zone,
                } => {
                    if let Some(entry) = self.surfaces.get_mut(&id) {
                        entry.spec.size = size;
                        entry.spec.margin = margin;
                        entry.spec.exclusive_zone = exclusive_zone;
                        entry.layer_surface.set_size(size.0, size.1);
                        entry
                            .layer_surface
                            .set_margin(margin.0, margin.1, margin.2, margin.3);
                        entry.layer_surface.set_exclusive_zone(exclusive_zone);
                        entry.layer_surface.commit();
                        entry.dirty = true;
                    }
                }
                BridgeCommand::RequestRedraw(id) => {
                    if let Some(entry) = self.surfaces.get_mut(&id) {
                        entry.dirty = true;
                    }
                }
                BridgeCommand::SetAnimationActive { id, active } => {
                    if let Some(entry) = self.surfaces.get_mut(&id) {
                        let was_animating = entry.animating;
                        entry.animating = active;
                        if active
                            && !was_animating
                            && entry.configured
                            && entry.spec.visible
                            && !entry.pending_frame_callback
                        {
                            entry.dirty = true;
                        }
                    }
                }
                BridgeCommand::CloseSurface(id) => {
                    if let Some(mut entry) = self.surfaces.remove(&id) {
                        let proto_id = entry.layer_surface.wl_surface().id().protocol_id();
                        self.wl_id_to_surface.remove(&proto_id);
                        drop(entry.wgpu_surface.take());
                        drop(entry.renderer.take());
                        if let Some(blur) = entry.blur_surface.take() {
                            blur.destroy();
                        }
                        drop(entry.layer_surface);
                    }
                }
                BridgeCommand::Exit => {
                    self.should_exit = true;
                }
            }
        }
    }

    fn ensure_compositor_and_surface(&mut self, id: SurfaceId) -> Result<(), BridgeError> {
        let Some(entry) = self.surfaces.get(&id) else {
            return Ok(());
        };
        if !entry.configured || entry.logical_size.width == 0 || entry.logical_size.height == 0 {
            return Ok(());
        }

        let display_ptr = NonNull::new(self.conn.backend().display_ptr().cast())
            .ok_or(BridgeError::NullHandle)?;
        let surface_ptr = NonNull::new(entry.layer_surface.wl_surface().id().as_ptr().cast())
            .ok_or(BridgeError::NullHandle)?;
        let handle = WaylandSurfaceHandle::new(display_ptr, surface_ptr);

        if self.compositor.is_none() {
            let comp = futures::executor::block_on(Compositor::request(
                Settings::default(),
                Some(handle),
                Shell::headless(),
            ))?;
            self.compositor = Some(comp);
        }

        let Some(comp) = self.compositor.as_mut() else {
            return Ok(());
        };
        let Some(entry) = self.surfaces.get_mut(&id) else {
            return Ok(());
        };

        let phys_w = entry.logical_size.width.saturating_mul(entry.scale_factor);
        let phys_h = entry.logical_size.height.saturating_mul(entry.scale_factor);

        if entry.wgpu_surface.is_none() {
            entry.wgpu_surface = Some(comp.create_surface(handle, phys_w, phys_h));
            entry.renderer = Some(comp.create_renderer());
        } else if let Some(surf) = entry.wgpu_surface.as_mut() {
            comp.configure_surface(surf, phys_w, phys_h);
        }

        entry.viewport = Some(Viewport::with_physical_size(
            Size::new(phys_w, phys_h),
            entry.scale_factor as f32,
        ));
        entry.dirty = true;
        Ok(())
    }

    fn process_and_render_surfaces(&mut self) -> Result<(), BridgeError> {
        let ids: Vec<SurfaceId> = self.surfaces.keys().copied().collect();
        let mut produced_messages = Vec::new();
        let mut dummy_clipboard = clipboard::Null;

        let mut presented_cmds = Vec::new();
        for id in ids {
            let Some(entry) = self.surfaces.get_mut(&id) else {
                continue;
            };
            if !entry.configured || !entry.spec.visible {
                entry.events.clear();
                continue;
            }
            if !entry.dirty && entry.events.is_empty() {
                continue;
            }

            let Some(renderer) = entry.renderer.as_mut() else {
                continue;
            };
            let Some(viewport) = entry.viewport.as_ref() else {
                continue;
            };
            let Some(cache) = entry.cache.take() else {
                continue;
            };

            let logical = Size::new(
                entry.logical_size.width as f32,
                entry.logical_size.height as f32,
            );
            let events = std::mem::take(&mut entry.events);
            let cursor = entry.cursor;
            let theme = self.program.theme(id);

            let mut ui = UserInterface::build(self.program.view(id), logical, cache, renderer);
            if !events.is_empty() {
                let _ = ui.update(
                    &events,
                    cursor,
                    renderer,
                    &mut dummy_clipboard,
                    &mut produced_messages,
                );
            }
            ui.draw(renderer, &theme, &Style::default(), cursor);
            entry.cache = Some(ui.into_cache());

            if let (Some(comp), Some(wgpu_surf)) =
                (self.compositor.as_mut(), entry.wgpu_surface.as_mut())
            {
                let wl_surf = entry.layer_surface.wl_surface();
                let need_frame_cb = entry.animating && !entry.pending_frame_callback;
                if comp
                    .present(renderer, wgpu_surf, viewport, Color::TRANSPARENT, || {
                        if need_frame_cb {
                            wl_surf.frame(&self.qh, FrameCallbackData(wl_surf.clone()));
                        }
                    })
                    .is_ok()
                {
                    if need_frame_cb {
                        entry.pending_frame_callback = true;
                    }
                    presented_cmds.extend(self.program.on_presented(id));
                }
            }
            entry.dirty = false;
        }

        for msg in produced_messages {
            let cmds = self.program.update(msg);
            self.apply_commands(cmds);
        }
        self.apply_commands(presented_cmds);

        Ok(())
    }
}

/// Runs the Wayland ↔ `iced_wgpu` bridge event loop for the given [`ShellProgram`].
pub fn run_bridge<P: ShellProgram + 'static>(mut program: P) -> Result<(), BridgeError> {
    ensure_mangohud_disabled();
    let conn = Connection::connect_to_env()?;
    let (globals, event_queue) = registry_queue_init::<BridgeState<P>>(&conn)?;
    let qh = event_queue.handle();

    let registry_state = RegistryState::new(&globals);
    let compositor_state = CompositorState::bind(&globals, &qh)?;
    let output_state = OutputState::new(&globals, &qh);
    let seat_state = SeatState::new(&globals, &qh);
    let layer_shell = LayerShell::bind(&globals, &qh)?;
    let bg_effect = BackgroundEffectState::new(&globals, &qh);

    let initial_specs = program.boot();

    let mut state = BridgeState {
        conn: conn.clone(),
        qh,
        registry_state,
        compositor_state,
        output_state,
        seat_state,
        layer_shell,
        bg_effect,
        pointer: None,
        keyboard: None,
        pointer_surface_id: None,
        keyboard_surface_id: None,
        modifiers: Modifiers::empty(),
        compositor: None,
        surfaces: HashMap::new(),
        wl_id_to_surface: HashMap::new(),
        program,
        should_exit: false,
    };

    for spec in initial_specs {
        state.spawn_surface(spec);
    }

    let mut event_loop: EventLoop<BridgeState<P>> = EventLoop::try_new()?;
    WaylandSource::new(conn, event_queue)
        .insert(event_loop.handle())
        .map_err(|e| BridgeError::WaylandInsert(e.error.to_string()))?;

    let (msg_tx, msg_rx) = calloop::channel::channel::<P::Message>();
    state.program.on_boot(BridgeHandle::new(msg_tx));
    event_loop
        .handle()
        .insert_source(msg_rx, |evt, _, state| {
            if let calloop::channel::Event::Msg(msg) = evt {
                let cmds = state.program.update(msg);
                state.apply_commands(cmds);
            }
        })
        .map_err(|e| BridgeError::WaylandInsert(e.error.to_string()))?;

    while !state.should_exit {
        event_loop.dispatch(None, &mut state)?;
        state.process_and_render_surfaces()?;
    }

    // Explicitly tear down all `wgpu::Surface`s and `Compositor` while `wl_surface`s
    // and `wl_display` are still alive.
    for (_, mut entry) in state.surfaces.drain() {
        drop(entry.wgpu_surface.take());
        drop(entry.renderer.take());
        if let Some(blur) = entry.blur_surface.take() {
            blur.destroy();
        }
        drop(entry.layer_surface);
    }
    drop(state.compositor.take());
    let _ = state.conn.flush();

    Ok(())
}

impl<P: ShellProgram + 'static> CompositorHandler for BridgeState<P> {
    fn scale_factor_changed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        surface: &wl_surface::WlSurface,
        new_factor: i32,
    ) {
        if let Some(id) = self.surface_id_for_wl(surface)
            && let Some(entry) = self.surfaces.get_mut(&id)
        {
            entry.scale_factor = new_factor.max(1) as u32;
            let _ = self.ensure_compositor_and_surface(id);
        }
    }

    fn transform_changed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _new_transform: wl_output::Transform,
    ) {
    }

    fn frame(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        surface: &wl_surface::WlSurface,
        _time: u32,
    ) {
        let Some(id) = self.surface_id_for_wl(surface) else {
            return;
        };
        let mut active = false;
        if let Some(entry) = self.surfaces.get_mut(&id) {
            entry.pending_frame_callback = false;
            active = entry.animating && entry.spec.visible;
            if active {
                entry.dirty = true;
            }
        }
        if active {
            let cmds = self.program.on_frame(id, Instant::now());
            self.apply_commands(cmds);
        }
    }

    fn surface_enter(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _output: &wl_output::WlOutput,
    ) {
    }

    fn surface_leave(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _output: &wl_output::WlOutput,
    ) {
    }
}

impl<P: ShellProgram + 'static> OutputHandler for BridgeState<P> {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.output_state
    }
    fn new_output(
        &mut self,
        _c: &Connection,
        _qh: &QueueHandle<Self>,
        output: wl_output::WlOutput,
    ) {
        self.notify_output(&output);
    }
    fn update_output(
        &mut self,
        _c: &Connection,
        _qh: &QueueHandle<Self>,
        output: wl_output::WlOutput,
    ) {
        self.notify_output(&output);
    }
    fn output_destroyed(
        &mut self,
        _c: &Connection,
        _qh: &QueueHandle<Self>,
        _o: wl_output::WlOutput,
    ) {
    }
}

impl<P: ShellProgram + 'static> BridgeState<P> {
    fn notify_output(&mut self, output: &wl_output::WlOutput) {
        let Some(info) = self.output_state.info(output) else {
            return;
        };
        let Some((w, h)) = info.logical_size else {
            return;
        };
        let name = info.name.unwrap_or_else(|| "default".to_string());
        let cmds = self.program.on_output_changed(
            &name,
            w.max(1) as u32,
            h.max(1) as u32,
            info.scale_factor.max(1),
        );
        self.apply_commands(cmds);
    }
}

impl<P: ShellProgram + 'static> BackgroundEffectHandler for BridgeState<P> {
    fn background_effect_state(&mut self) -> &mut BackgroundEffectState {
        &mut self.bg_effect
    }
    fn update_capabilities(&mut self) {}
}

impl<P: ShellProgram + 'static> LayerShellHandler for BridgeState<P> {
    fn closed(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, layer: &LayerSurface) {
        if let Some(id) = self.surface_id_for_wl(layer.wl_surface()) {
            self.surfaces.remove(&id);
        }
    }

    fn configure(
        &mut self,
        _conn: &Connection,
        qh: &QueueHandle<Self>,
        layer: &LayerSurface,
        configure: LayerSurfaceConfigure,
        _serial: u32,
    ) {
        let Some(id) = self.surface_id_for_wl(layer.wl_surface()) else {
            return;
        };
        let mut fullscreen_anchor_size = None;
        if let Some(entry) = self.surfaces.get_mut(&id) {
            entry.logical_size =
                Size::new(configure.new_size.0.max(1), configure.new_size.1.max(1));
            entry.configured = true;
            if entry
                .spec
                .anchor
                .contains(Anchor::TOP | Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT)
                && configure.new_size.0 > 0
                && configure.new_size.1 > 0
            {
                let output_name = match &entry.spec.output {
                    OutputTarget::Auto => "default".to_string(),
                    OutputTarget::Named(n) => n.clone(),
                };
                fullscreen_anchor_size = Some((
                    output_name,
                    configure.new_size.0,
                    configure.new_size.1,
                    entry.scale_factor as i32,
                ));
            }
            apply_blur_regions(
                &self.compositor_state,
                &self.bg_effect,
                &mut entry.blur_surface,
                entry.layer_surface.wl_surface(),
                &entry.spec.blur_regions,
                entry.spec.visible,
                qh,
            );
        }
        if let Some((name, w, h, scale)) = fullscreen_anchor_size {
            let cmds = self.program.on_output_changed(&name, w, h, scale);
            self.apply_commands(cmds);
        }
        let _ = self.ensure_compositor_and_surface(id);
    }
}

impl<P: ShellProgram + 'static> SeatHandler for BridgeState<P> {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seat_state
    }

    fn new_seat(&mut self, _c: &Connection, _qh: &QueueHandle<Self>, _seat: wl_seat::WlSeat) {}

    fn new_capability(
        &mut self,
        _conn: &Connection,
        qh: &QueueHandle<Self>,
        seat: wl_seat::WlSeat,
        capability: Capability,
    ) {
        if capability == Capability::Pointer && self.pointer.is_none() {
            self.pointer = self.seat_state.get_pointer(qh, &seat).ok();
        }
        if capability == Capability::Keyboard && self.keyboard.is_none() {
            self.keyboard = self.seat_state.get_keyboard(qh, &seat, None).ok();
        }
    }

    fn remove_capability(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _seat: wl_seat::WlSeat,
        capability: Capability,
    ) {
        if capability == Capability::Pointer
            && let Some(p) = self.pointer.take()
        {
            p.release();
        }
        if capability == Capability::Keyboard
            && let Some(k) = self.keyboard.take()
        {
            k.release();
        }
    }

    fn remove_seat(&mut self, _c: &Connection, _qh: &QueueHandle<Self>, _seat: wl_seat::WlSeat) {}
}

impl<P: ShellProgram + 'static> PointerHandler for BridgeState<P> {
    fn pointer_frame(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _pointer: &wl_pointer::WlPointer,
        events: &[PointerEvent],
    ) {
        let mut cmds = Vec::new();
        for ev in events {
            let Some(id) = self.surface_id_for_wl(&ev.surface) else {
                continue;
            };
            if matches!(ev.kind, PointerEventKind::Enter { .. }) {
                self.pointer_surface_id = Some(id);
            }
            let target_id = self.pointer_surface_id.unwrap_or(id);
            let pos = (ev.position.0 as f32, ev.position.1 as f32);
            let snap = match ev.kind {
                PointerEventKind::Enter { .. } | PointerEventKind::Motion { .. } => {
                    Some(PointerEventSnapshot::Motion { pos })
                }
                PointerEventKind::Press { button, .. } => {
                    Some(PointerEventSnapshot::Press { pos, button })
                }
                PointerEventKind::Release { button, .. } => {
                    Some(PointerEventSnapshot::Release { pos, button })
                }
                PointerEventKind::Leave { .. } => Some(PointerEventSnapshot::Leave),
                PointerEventKind::Axis { .. } => None,
            };
            if let Some(entry) = self.surfaces.get_mut(&target_id) {
                match ev.kind {
                    PointerEventKind::Leave { .. } => entry.cursor = mouse::Cursor::Unavailable,
                    _ => {
                        entry.cursor = mouse::Cursor::Available(Point::new(pos.0, pos.1));
                    }
                }
                translate_pointer_event(ev, &mut entry.events);
                entry.dirty = true;
            }
            if let Some(s) = snap {
                cmds.extend(self.program.on_pointer_event(target_id, &s));
            }
            if matches!(ev.kind, PointerEventKind::Leave { .. }) {
                self.pointer_surface_id = None;
            }
        }
        self.apply_commands(cmds);
    }
}

impl<P: ShellProgram + 'static> KeyboardHandler for BridgeState<P> {
    fn enter(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _keyboard: &wl_keyboard::WlKeyboard,
        surface: &wl_surface::WlSurface,
        _serial: u32,
        _raw: &[u32],
        _keysyms: &[Keysym],
    ) {
        self.keyboard_surface_id = self.surface_id_for_wl(surface);
    }

    fn leave(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _keyboard: &wl_keyboard::WlKeyboard,
        _surface: &wl_surface::WlSurface,
        _serial: u32,
    ) {
        self.keyboard_surface_id = None;
    }

    fn press_key(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _keyboard: &wl_keyboard::WlKeyboard,
        _serial: u32,
        event: KeyEvent,
    ) {
        if let Some(id) = self.keyboard_surface_id
            && let Some(entry) = self.surfaces.get_mut(&id)
        {
            entry
                .events
                .push(translate_key_event(&event, true, self.modifiers));
            entry.dirty = true;
        }
    }

    fn release_key(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _keyboard: &wl_keyboard::WlKeyboard,
        _serial: u32,
        event: KeyEvent,
    ) {
        if let Some(id) = self.keyboard_surface_id
            && let Some(entry) = self.surfaces.get_mut(&id)
        {
            entry
                .events
                .push(translate_key_event(&event, false, self.modifiers));
            entry.dirty = true;
        }
    }

    fn repeat_key(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _keyboard: &wl_keyboard::WlKeyboard,
        _serial: u32,
        event: KeyEvent,
    ) {
        if let Some(id) = self.keyboard_surface_id
            && let Some(entry) = self.surfaces.get_mut(&id)
        {
            entry
                .events
                .push(translate_key_event(&event, true, self.modifiers));
            entry.dirty = true;
        }
    }

    fn update_modifiers(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _keyboard: &wl_keyboard::WlKeyboard,
        _serial: u32,
        modifiers: SctkMods,
        _raw_modifiers: RawModifiers,
        _layout: u32,
    ) {
        self.modifiers = translate_modifiers(modifiers);
    }
}

impl<P: ShellProgram + 'static> ProvidesRegistryState for BridgeState<P> {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }
    registry_handlers![OutputState, SeatState];
}

delegate_registry!(@<P: ShellProgram + 'static> BridgeState<P>);
delegate_dispatch2!(@<P: ShellProgram + 'static> BridgeState<P>);
