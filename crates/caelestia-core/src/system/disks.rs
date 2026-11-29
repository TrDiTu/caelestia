//! Mounted filesystem monitor (`sysinfo::Disks`, zero `df` subprocesses).

use serde::{Deserialize, Serialize};
use sysinfo::Disks;

/// Snapshot of a mounted filesystem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiskInfo {
    pub name: String,
    pub mount_point: String,
    pub file_system: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub used_bytes: u64,
    pub is_removable: bool,
}

/// Reads mounted disks directly via `sysinfo`.
pub struct DiskMonitor;

impl DiskMonitor {
    /// Lists non-empty mounted filesystems sorted by mount point.
    #[must_use]
    pub fn snapshot() -> Vec<DiskInfo> {
        let disks = Disks::new_with_refreshed_list();
        let mut list: Vec<DiskInfo> = disks
            .list()
            .iter()
            .filter(|d| d.total_space() > 0)
            .map(|d| {
                let total = d.total_space();
                let avail = d.available_space();
                DiskInfo {
                    name: d.name().to_string_lossy().into_owned(),
                    mount_point: d.mount_point().to_string_lossy().into_owned(),
                    file_system: d.file_system().to_string_lossy().into_owned(),
                    total_bytes: total,
                    available_bytes: avail,
                    used_bytes: total.saturating_sub(avail),
                    is_removable: d.is_removable(),
                }
            })
            .collect();
        list.sort_by(|a, b| a.mount_point.cmp(&b.mount_point));
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_lists_at_least_root_filesystem() {
        let disks = DiskMonitor::snapshot();
        assert!(!disks.is_empty());
    }
}
