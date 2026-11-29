//! Global and per-screen drawer visibilities (`DrawerVisibilities.qml` & `Visibilities.qml`).

use std::collections::HashMap;

/// Per-screen panel visibility state (`DrawerVisibilities.qml`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DrawerVisibilities {
    pub bar: bool,
    pub dock_panel: bool,
    pub dashboard: bool,
    pub launcher: bool,
    pub session: bool,
    pub sidebar: bool,
    pub sidebar_suspended: bool,
    pub utilities: bool,
    pub overview: bool,
    pub popouts: bool,
    pub popout_is_detached: bool,
    pub popout_is_context: bool,
    pub popout_stays_open: bool,
    pub popout_is_dock: bool,
    pub osd: bool,
    pub notifications: bool,
    pub toasts: bool,
}

impl DrawerVisibilities {
    /// Returns `true` when any transient modal/overlay panel is open (`ContentWindow.transientOverlayOpen`).
    #[must_use]
    pub const fn transient_overlay_open(
        &self,
        config_launcher: bool,
        config_dashboard: bool,
        config_session: bool,
        config_utilities: bool,
        global_launcher_open: bool,
    ) -> bool {
        self.popout_is_detached
            || self.popout_is_context
            || (self.popout_stays_open && self.popouts)
            || (self.popouts && !self.popout_is_dock)
            || self.overview
            || (global_launcher_open && config_launcher)
            || (config_dashboard && self.dashboard)
            || (config_session && self.session)
            || (config_utilities && self.utilities)
    }
}

/// Global multi-screen visibility coordinator (`Visibilities.qml`).
#[derive(Debug, Clone, Default)]
pub struct GlobalVisibilities {
    pub screens: HashMap<String, DrawerVisibilities>,
    pub launcher_screen: Option<String>,
    pub launcher_mode: String,
    pub sidebar_pinned: bool,
    pub sidebar_width: u32,
    pub sidebar_resizing: bool,
    pub open_dialogs: usize,
    pub focus_grab_active: bool,
}

impl GlobalVisibilities {
    /// Registers or returns mutable per-screen visibilities.
    pub fn ensure_screen(&mut self, screen_name: &str) -> &mut DrawerVisibilities {
        self.screens.entry(screen_name.to_string()).or_default()
    }

    /// Removes a disconnected screen, clearing launcher ownership if it owned it.
    pub fn unload_screen(&mut self, screen_name: &str) {
        self.screens.remove(screen_name);
        if self.launcher_screen.as_deref() == Some(screen_name) {
            self.launcher_screen = None;
            self.launcher_mode.clear();
        }
    }

    /// Sets single-owner launcher state across all screens (`Visibilities.setLauncherOwner`).
    pub fn set_launcher_open(&mut self, screen_name: &str, open: bool, mode: &str) {
        if open {
            for (name, vis) in &mut self.screens {
                vis.launcher = name == screen_name;
            }
            self.launcher_screen = Some(screen_name.to_string());
            self.launcher_mode = mode.to_string();
        } else if self.launcher_screen.as_deref() == Some(screen_name) {
            if let Some(vis) = self.screens.get_mut(screen_name) {
                vis.launcher = false;
            }
            self.launcher_screen = None;
            self.launcher_mode.clear();
        }
    }

    /// Returns `true` when `launcher` is open on a *different* screen (`ContentWindow.foreignLauncherOpen`).
    #[must_use]
    pub fn foreign_launcher_open(&self, screen_name: &str) -> bool {
        self.launcher_screen
            .as_deref()
            .is_some_and(|owner| owner != screen_name)
    }

    /// Returns `true` when any screen has a context/sticky popout open.
    #[must_use]
    pub fn context_popout_open(&self) -> bool {
        self.screens
            .values()
            .any(|v| v.popout_is_context || (v.popout_stays_open && v.popouts))
    }

    /// Returns `true` when outside clicks should pass through even with `sidebar` open (`sidebarPassthrough`).
    #[must_use]
    pub fn sidebar_passthrough(
        &self,
        screen_name: &str,
        config_launcher: bool,
        config_dashboard: bool,
        config_session: bool,
        config_utilities: bool,
    ) -> bool {
        let Some(vis) = self.screens.get(screen_name) else {
            return false;
        };
        let transient = vis.transient_overlay_open(
            config_launcher,
            config_dashboard,
            config_session,
            config_utilities,
            self.launcher_screen.is_some(),
        );
        vis.sidebar && (self.sidebar_pinned || self.open_dialogs > 0) && !transient
    }

    /// Applies fullscreen suppression (`ContentWindow.onActualFullscreenChanged` & `onHasFullscreenChanged`).
    pub fn set_fullscreen(&mut self, screen_name: &str, actual_fullscreen: bool) {
        let Some(vis) = self.screens.get_mut(screen_name) else {
            return;
        };
        if actual_fullscreen {
            if vis.sidebar && self.sidebar_pinned {
                vis.sidebar_suspended = true;
                vis.sidebar = false;
            }
            vis.launcher = false;
            vis.session = false;
            vis.dashboard = false;
            vis.popouts = false;
            if self.launcher_screen.as_deref() == Some(screen_name) {
                self.launcher_screen = None;
                self.launcher_mode.clear();
            }
        } else if vis.sidebar_suspended {
            vis.sidebar_suspended = false;
            if self.sidebar_pinned {
                vis.sidebar = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_launcher_owner_and_fullscreen_sidebar_suspend() {
        let mut gv = GlobalVisibilities {
            sidebar_pinned: true,
            ..Default::default()
        };
        gv.ensure_screen("DP-1").sidebar = true;
        gv.ensure_screen("HDMI-A-1");

        gv.set_launcher_open("DP-1", true, "apps");
        assert!(gv.foreign_launcher_open("HDMI-A-1"));
        assert!(!gv.foreign_launcher_open("DP-1"));

        gv.set_fullscreen("DP-1", true);
        assert!(!gv.screens["DP-1"].sidebar);
        assert!(gv.screens["DP-1"].sidebar_suspended);
        assert!(gv.launcher_screen.is_none());

        gv.set_fullscreen("DP-1", false);
        assert!(gv.screens["DP-1"].sidebar);
        assert!(!gv.screens["DP-1"].sidebar_suspended);
    }
}
