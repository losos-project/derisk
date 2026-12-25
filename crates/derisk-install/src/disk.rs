//! A disk the backend offers, and how a list names it.

use derisk_nearest::Nearest;
use serde::{Deserialize, Serialize};

/// A disk the backend offers.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Disk {
    /// The device node, such as `/dev/nvme0n1`.
    pub path: String,
    /// The kernel's name for it, such as `nvme0n1`.
    pub name: String,
    /// The model, when the disk reports one.
    #[serde(default)]
    pub model: String,
    /// Bytes.
    pub size: u64,
    /// Whether it is removable, such as a USB stick or an SD card.
    #[serde(default)]
    pub removable: bool,
    /// The kernel's number for it, which another disk under the same name
    /// does not get. 0 from a backend that does not say.
    #[serde(default)]
    pub seq: u64,
}

impl Disk {
    /// The size in decimal units, as drives are sold.
    #[must_use]
    pub fn size_text(&self) -> String {
        human_size(self.size)
    }

    /// How a list names it: the model, or the kernel name when there is
    /// none.
    #[must_use]
    pub fn title(&self) -> &str {
        if self.model.trim().is_empty() {
            &self.name
        } else {
            self.model.trim()
        }
    }
}

/// Bytes in decimal units: `21.5 GB`.
#[must_use]
pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value: f64 = bytes.nearest();
    let mut unit = 0;
    while value >= 1000.0 && unit < UNITS.len() - 1 {
        value /= 1000.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}
