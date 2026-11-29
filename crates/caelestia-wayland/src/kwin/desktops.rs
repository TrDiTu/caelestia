//! KWin `org_kde_plasma_virtual_desktop_management` (capped @ v2).

#![forbid(unsafe_code)]

use std::collections::HashMap;

use wayland_protocols_plasma::plasma_virtual_desktop::client::org_kde_plasma_virtual_desktop::OrgKdePlasmaVirtualDesktop;

#[derive(Debug, Clone)]
pub struct VirtualDesktopInfo {
    pub id: String,
    pub name: String,
    pub position: u32,
    pub active: bool,
    pub handle: Option<OrgKdePlasmaVirtualDesktop>,
}

#[derive(Debug, Default)]
pub struct VirtualDesktopStore {
    desktops: HashMap<String, VirtualDesktopInfo>,
}

impl VirtualDesktopStore {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn upsert(&mut self, id: String, position: u32, handle: OrgKdePlasmaVirtualDesktop) {
        self.desktops
            .entry(id.clone())
            .and_modify(|d| {
                d.position = position;
                d.handle = Some(handle.clone());
            })
            .or_insert_with(|| VirtualDesktopInfo {
                id,
                name: String::new(),
                position,
                active: false,
                handle: Some(handle),
            });
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut VirtualDesktopInfo> {
        self.desktops.get_mut(id)
    }

    pub fn remove(&mut self, id: &str) {
        self.desktops.remove(id);
    }

    pub fn set_active(&mut self, active_id: &str) {
        for d in self.desktops.values_mut() {
            d.active = d.id == active_id;
        }
    }

    #[must_use]
    pub fn ordered(&self) -> Vec<&VirtualDesktopInfo> {
        let mut out: Vec<&VirtualDesktopInfo> = self.desktops.values().collect();
        out.sort_by_key(|d| d.position);
        out
    }

    #[must_use]
    pub fn current(&self) -> Option<&VirtualDesktopInfo> {
        self.desktops.values().find(|d| d.active)
    }
}
