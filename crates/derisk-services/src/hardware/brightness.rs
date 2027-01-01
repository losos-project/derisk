//! The panel backlight, one fifth of its range at a time, through logind.

use std::path::Path;

use super::Change;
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

pub(super) fn apply(down: bool) -> Result<Option<Change>, String> {
    let backlight = backlight::find(Path::new(CLASS_DIR));
    let now = backlight.and_then(|light| Some((light.brightness()?, light)));
    let Some((current, light)) = now else {
        return Ok(None);
    };
    let level = step_level(current, light.max, down);
    backlight::set(&light.name, level)?;
    Ok(Some(Change::Brightness(Change::percent(level, light.max))))
}
