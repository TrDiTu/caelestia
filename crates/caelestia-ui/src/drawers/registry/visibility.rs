//! Visibility, ownership, fullscreen suppression, and passthrough rules (`Visibilities.qml`).

use super::{DrawerId, DrawerOwnership, DrawerRegistry};

impl DrawerRegistry {
    /// Opens or closes a drawer, enforcing `enabled`, `SingleGlobal` ownership,
    /// and single-transient-surface exclusivity (`57dfdd03`).
    pub fn set_open(&mut self, screen_name: &str, id: DrawerId, open: bool) {
        let Some(desc) = self.descriptors.iter().find(|d| d.id == id).copied() else {
            return;
        };
        if !desc.enabled && open {
            return;
        }
        self.ensure_screen(screen_name);

        if open && desc.is_transient_overlay {
            let to_close: Vec<DrawerId> = self
                .descriptors
                .iter()
                .filter(|d| d.id != id && d.is_transient_overlay)
                .map(|d| d.id)
                .collect();
            for other in to_close {
                if let Some(st) = self.state_mut(screen_name, other) {
                    st.open = false;
                }
                if self.global_owners.get(&other).map(String::as_str) == Some(screen_name) {
                    self.global_owners.remove(&other);
                }
            }
        }

        match desc.ownership {
            DrawerOwnership::PerScreen => {
                if let Some(st) = self.state_mut(screen_name, id) {
                    st.open = open;
                }
            }
            DrawerOwnership::SingleGlobal => {
                if open {
                    for (name, map) in &mut self.screens {
                        if let Some(st) = map.get_mut(&id) {
                            st.open = name == screen_name;
                        }
                    }
                    self.global_owners.insert(id, screen_name.to_string());
                } else if self.global_owners.get(&id).map(String::as_str) == Some(screen_name) {
                    if let Some(st) = self.state_mut(screen_name, id) {
                        st.open = false;
                    }
                    self.global_owners.remove(&id);
                }
            }
        }
    }

    /// Returns `true` when a `SingleGlobal` drawer is open on a *different* screen.
    #[must_use]
    pub fn foreign_global_open(&self, screen_name: &str, id: DrawerId) -> bool {
        self.global_owners
            .get(&id)
            .is_some_and(|owner| owner != screen_name)
    }

    /// Applies fullscreen suppression across all registered drawers on `screen_name`.
    pub fn set_fullscreen(&mut self, screen_name: &str, actual_fullscreen: bool) {
        self.ensure_screen(screen_name);
        for desc in &self.descriptors {
            if let Some(map) = self.screens.get_mut(screen_name)
                && let Some(st) = map.get_mut(&desc.id)
            {
                if actual_fullscreen {
                    if desc.pinnable && st.open && st.pinned {
                        st.suspended = true;
                        st.open = false;
                    }
                    if desc.suppress_on_fullscreen {
                        st.open = false;
                        if desc.ownership == DrawerOwnership::SingleGlobal
                            && self.global_owners.get(&desc.id).map(String::as_str)
                                == Some(screen_name)
                        {
                            self.global_owners.remove(&desc.id);
                        }
                    }
                } else if desc.pinnable && st.suspended {
                    st.suspended = false;
                    if st.pinned {
                        st.open = true;
                    }
                }
            }
        }
    }

    /// Returns `true` when any transient overlay drawer is open on `screen_name`.
    #[must_use]
    pub fn transient_overlay_open(&self, screen_name: &str) -> bool {
        let Some(map) = self.screens.get(screen_name) else {
            return false;
        };
        self.descriptors.iter().any(|desc| {
            desc.enabled
                && desc.is_transient_overlay
                && (map.get(&desc.id).is_some_and(|s| s.open)
                    || (desc.ownership == DrawerOwnership::SingleGlobal
                        && self.global_owners.contains_key(&desc.id)))
        })
    }

    /// Returns `true` when outside clicks should pass through (`sidebar_passthrough`).
    #[must_use]
    pub fn sidebar_passthrough(&self, screen_name: &str, open_dialogs: usize) -> bool {
        let Some(map) = self.screens.get(screen_name) else {
            return false;
        };
        let has_pinnable_open = self.descriptors.iter().any(|desc| {
            desc.enabled
                && desc.pinnable
                && map
                    .get(&desc.id)
                    .is_some_and(|s| s.open && (s.pinned || open_dialogs > 0))
        });
        has_pinnable_open && !self.transient_overlay_open(screen_name)
    }
}
