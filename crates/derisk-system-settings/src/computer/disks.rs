//! The disks that are built in.

use std::path::Path;

use derisk_install::install::human_size;

use super::Computer;

/// The disks in `/sys/block`.
pub(super) struct Disks;

impl Disks {
    /// Every one by its model, where it has one, and its size.
    pub(super) fn names(root: &Path) -> Vec<String> {
        let disks = Computer::entries(&root.join("sys/block"));
        disks.iter().filter_map(|disk| Self::name(disk)).collect()
    }

    /// The name of `disk`. None for what is no hardware, such as an image
    /// that is open as a disk, for a stick or a card, and for an empty drive.
    fn name(disk: &Path) -> Option<String> {
        let says = |file: &str| Computer::line(&disk.join(file));
        let is = |file: &str| says(file).is_some_and(|said| said == "1");
        if is("removable") || is("hidden") || !derisk_sys::fs::exists(disk.join("device")) {
            return None;
        }
        // The kernel counts in these whatever the disk's own blocks are.
        let sectors: u64 = says("size")?.parse().ok().filter(|&size| size > 0)?;
        let size = human_size(sectors.saturating_mul(512));
        let model = says("device/model").or_else(|| says("device/name"));
        Some(model.map_or_else(|| size.clone(), |model| format!("{model}, {size}")))
    }
}
