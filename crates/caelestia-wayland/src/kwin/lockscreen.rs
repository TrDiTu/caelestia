//! KWin `kde_lockscreen_overlay_v1` helper (KDE's `kscreenlocker_greet` QML remains intact).

#![forbid(unsafe_code)]

use wayland_client::protocol::wl_surface::WlSurface;
use wayland_protocols_plasma::lockscreen_overlay::v1::client::kde_lockscreen_overlay_v1::KdeLockscreenOverlayV1;

/// Requests KWin to allow `surface` (e.g. an OSD or media overlay) above the KDE lockscreen.
pub fn allow_lockscreen_overlay(overlay: &KdeLockscreenOverlayV1, surface: &WlSurface) {
    overlay.allow(surface);
}
