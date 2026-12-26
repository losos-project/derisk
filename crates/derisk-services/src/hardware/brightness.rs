//! The panel backlight, one fifth of its range at a time, through logind.

use std::path::Path;

use derisk_login::backlight::{self, CLASS_DIR};

/// The level one brightness key away from `current`, at least one step
/// and never past `max`.
#[must_use]
pub fn step_level(current: u32, max: u32, down: bool) -> u32 {
    let step = (max / 20).max(1);
    if down {
        current.saturating_sub(step)
    } else {
        current.saturating_add(step).min(max)
    }
}

/// The backlight's name and the level a key would set, if there is one.
#[must_use]
pub fn next(class_dir: &Path, down: bool) -> Option<(String, u32)> {
    let backlight = backlight::find(class_dir)?;
    let current = backlight.brightness()?;
    Some((backlight.name, step_level(current, backlight.max, down)))
}

pub(super) fn apply(down: bool) -> Result<(), String> {
    match next(Path::new(CLASS_DIR), down) {
        Some((name, level)) => backlight::set(&name, level),
        None => Ok(()),
    }
}
