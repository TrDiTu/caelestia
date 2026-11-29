//! Hardware telemetry (`sysinfo` + `/sys/class/drm`) and unit formatters.

use std::path::Path;

use sysinfo::{Disks, Networks, System};

#[derive(Debug, Clone, PartialEq)]
pub struct TelemetrySnapshot {
    pub cpu_usage_percent: f32,
    pub mem_used_bytes: u64,
    pub mem_total_bytes: u64,
    pub swap_used_bytes: u64,
    pub swap_total_bytes: u64,
    pub disk_used_bytes: u64,
    pub disk_total_bytes: u64,
    pub net_rx_bytes: u64,
    pub net_tx_bytes: u64,
    pub drm_cards: Vec<String>,
}

/// Reusable telemetry sampler (avoids re-allocating `sysinfo` handles every tick).
pub struct TelemetrySampler {
    sys: System,
    disks: Disks,
    networks: Networks,
}

impl Default for TelemetrySampler {
    fn default() -> Self {
        Self::new()
    }
}

impl TelemetrySampler {
    #[must_use]
    pub fn new() -> Self {
        let mut sys = System::new();
        sys.refresh_cpu_usage();
        sys.refresh_memory();
        let disks = Disks::new_with_refreshed_list();
        let networks = Networks::new_with_refreshed_list();
        Self {
            sys,
            disks,
            networks,
        }
    }

    /// Samples CPU, memory, disk, network, and `/sys/class/drm` without spawning `nvidia-smi`.
    pub fn sample(&mut self) -> TelemetrySnapshot {
        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();
        self.disks.refresh(true);
        self.networks.refresh(true);

        let mut disk_total = 0u64;
        let mut disk_avail = 0u64;
        for d in self.disks.list() {
            if d.mount_point() == Path::new("/") {
                disk_total = d.total_space();
                disk_avail = d.available_space();
                break;
            }
        }

        let (mut rx, mut tx) = (0u64, 0u64);
        for (_name, net) in &self.networks {
            rx = rx.saturating_add(net.received());
            tx = tx.saturating_add(net.transmitted());
        }

        TelemetrySnapshot {
            cpu_usage_percent: self.sys.global_cpu_usage(),
            mem_used_bytes: self.sys.used_memory(),
            mem_total_bytes: self.sys.total_memory(),
            swap_used_bytes: self.sys.used_swap(),
            swap_total_bytes: self.sys.total_swap(),
            disk_used_bytes: disk_total.saturating_sub(disk_avail),
            disk_total_bytes: disk_total,
            net_rx_bytes: rx,
            net_tx_bytes: tx,
            drm_cards: list_drm_cards(),
        }
    }
}

fn list_drm_cards() -> Vec<String> {
    let Ok(entries) = std::fs::read_dir("/sys/class/drm") else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.starts_with("card") && !n.contains('-'))
        .collect()
}

#[must_use]
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut val = bytes as f64;
    let mut idx = 0usize;
    while val >= 1024.0 && idx < UNITS.len() - 1 {
        val /= 1024.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{bytes} B")
    } else {
        format!("{val:.1} {}", UNITS[idx])
    }
}

#[must_use]
pub fn format_temp(celsius: f32, use_fahrenheit: bool) -> String {
    if use_fahrenheit {
        format!("{:.0}°F", celsius * 1.8 + 32.0)
    } else {
        format!("{celsius:.0}°C")
    }
}

#[must_use]
pub fn format_duration(seconds: u64) -> String {
    let mins = seconds / 60;
    let secs = seconds % 60;
    format!("{mins:02}:{secs:02}")
}
