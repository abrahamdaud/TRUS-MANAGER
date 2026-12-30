//! Disk / partition / filesystem snapshot (sysinfo).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Instant;
use sysinfo::Disks;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskInfo {
    pub name: String,
    pub mount: PathBuf,
    pub fs: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub is_removable: bool,
}

impl DiskInfo {
    pub fn used_bytes(&self) -> u64 {
        self.total_bytes.saturating_sub(self.available_bytes)
    }

    pub fn used_percent(&self) -> f32 {
        if self.total_bytes == 0 {
            0.0
        } else {
            (self.used_bytes() as f64 / self.total_bytes as f64 * 100.0) as f32
        }
    }
}

#[derive(Debug, Default)]
pub struct StorageTable {
    pub disks: Vec<DiskInfo>,
    pub selected: Option<usize>,
    pub scroll: usize,
    pub last_refresh: Option<Instant>,
    pub health_notes: Vec<String>,
}

impl StorageTable {
    pub fn refresh(&mut self) {
        let disks = Disks::new_with_refreshed_list();
        let mut list = Vec::new();
        for d in disks.list() {
            list.push(DiskInfo {
                name: d.name().to_string_lossy().into_owned(),
                mount: d.mount_point().to_path_buf(),
                fs: d.file_system().to_string_lossy().into_owned(),
                total_bytes: d.total_space(),
                available_bytes: d.available_space(),
                is_removable: d.is_removable(),
            });
        }
        list.sort_by(|a, b| a.mount.cmp(&b.mount));
        self.disks = list;
        if self.selected.map(|i| i >= self.disks.len()).unwrap_or(true) {
            self.selected = if self.disks.is_empty() { None } else { Some(0) };
        }
        self.last_refresh = Some(Instant::now());
        self.health_notes = vec![
            "SMART: smartctl opsional (belum diintegrasikan)".into(),
        ];
    }

    pub fn move_selection(&mut self, delta: isize) {
        if self.disks.is_empty() {
            return;
        }
        let cur = self.selected.unwrap_or(0);
        let new = if delta < 0 {
            cur.saturating_sub((-delta) as usize)
        } else {
            (cur + delta as usize).min(self.disks.len() - 1)
        };
        self.selected = Some(new);
    }

    pub fn selected_disk(&self) -> Option<&DiskInfo> {
        self.selected.and_then(|i| self.disks.get(i))
    }
}

pub fn format_bytes(n: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    const TB: f64 = GB * 1024.0;
    let x = n as f64;
    if x >= TB {
        format!("{:.2} T", x / TB)
    } else if x >= GB {
        format!("{:.2} G", x / GB)
    } else if x >= MB {
        format!("{:.1} M", x / MB)
    } else if x >= KB {
        format!("{:.0} K", x / KB)
    } else {
        format!("{n} B")
    }
}
