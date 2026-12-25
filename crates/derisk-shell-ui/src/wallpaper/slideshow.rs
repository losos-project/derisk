//! A slideshow's pictures, their order and how long each stays.

use std::{
    path::{Path, PathBuf},
    time::Duration,
};

use derisk_nearest::Nearest;
use derisk_settings_model::{IMAGE_EXTENSIONS, Wallpaper};

/// The pictures directly inside `dir`, by name.
#[must_use]
pub fn slideshow_files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                        IMAGE_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str())
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    files
}

/// `0..n` in a fixed pseudo-random order for `seed` (xorshift Fisher–Yates;
/// a slideshow needs variety, not cryptographic randomness).
#[must_use]
pub fn shuffled(n: usize, seed: u64) -> Vec<usize> {
    let mut order: Vec<usize> = (0..n).collect();
    let mut x = seed | 1;
    for i in (1..n).rev() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        order.swap(i, (x % (i as u64 + 1)).nearest());
    }
    order
}

pub(super) fn interval(c: &Wallpaper) -> Duration {
    Duration::from_secs(u64::from(c.interval_min.max(1)) * 60)
}
