//! Isolated `unsafe` Wayland/WSI pointer interop and MangoHud Vulkan layer guard.

use std::ffi::c_void;
use std::ptr::NonNull;

use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawDisplayHandle,
    RawWindowHandle, WaylandDisplayHandle, WaylandWindowHandle,
};

/// Ensures `DISABLE_MANGOHUD=1` is set before initializing `wgpu`/Vulkan (prevents crash `0b448439`).
pub fn ensure_mangohud_disabled() {
    if std::env::var_os("DISABLE_MANGOHUD").is_none() {
        // SAFETY: Called once on the main thread prior to `wgpu::Instance` creation.
        #[expect(
            unsafe_code,
            reason = "Rust 2024 std::env::set_var requires unsafe; called before wgpu init"
        )]
        unsafe {
            std::env::set_var("DISABLE_MANGOHUD", "1");
        }
    }
}

/// Wraps raw Wayland display and surface pointers so `iced_wgpu::window::Compositor`
/// can construct and present a `wgpu::Surface<'static>`.
///
/// # Safety
/// The caller must ensure the underlying `wl_display` and `wl_surface` outlive any
/// `wgpu::Surface` created from this handle.
#[derive(Clone, Copy, Debug)]
pub struct WaylandSurfaceHandle {
    display: NonNull<c_void>,
    surface: NonNull<c_void>,
}

// SAFETY: Wayland display/surface pointers are only used on the Wayland/render thread
// to create a `wgpu::Surface`; `HasWindowHandle + HasDisplayHandle` require `Send + Sync`
// for `iced_graphics::compositor::Window`.
#[expect(
    unsafe_code,
    reason = "Wayland C pointers must implement Send + Sync for iced Window"
)]
unsafe impl Send for WaylandSurfaceHandle {}

#[expect(
    unsafe_code,
    reason = "Wayland C pointers must implement Send + Sync for iced Window"
)]
unsafe impl Sync for WaylandSurfaceHandle {}

impl WaylandSurfaceHandle {
    /// Creates a handle wrapper from non-null `wl_display` and `wl_surface` pointers.
    #[must_use]
    pub const fn new(display: NonNull<c_void>, surface: NonNull<c_void>) -> Self {
        Self { display, surface }
    }
}

impl HasDisplayHandle for WaylandSurfaceHandle {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        let raw = RawDisplayHandle::Wayland(WaylandDisplayHandle::new(self.display));
        // SAFETY: `self.display` is a valid non-null `wl_display` pointer tied to `&self`.
        #[expect(
            unsafe_code,
            reason = "raw-window-handle DisplayHandle::borrow_raw is unsafe"
        )]
        let handle = unsafe { DisplayHandle::borrow_raw(raw) };
        Ok(handle)
    }
}

impl HasWindowHandle for WaylandSurfaceHandle {
    fn window_handle(&self) -> Result<WindowHandleHolder<'_>, HandleError> {
        let raw = RawWindowHandle::Wayland(WaylandWindowHandle::new(self.surface));
        // SAFETY: `self.surface` is a valid non-null `wl_surface` pointer tied to `&self`.
        #[expect(
            unsafe_code,
            reason = "raw-window-handle WindowHandle::borrow_raw is unsafe"
        )]
        let handle = unsafe { WindowHandleHolder::borrow_raw(raw) };
        Ok(handle)
    }
}

type WindowHandleHolder<'a> = raw_window_handle::WindowHandle<'a>;
