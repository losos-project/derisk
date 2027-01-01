//! The keyboard's own light, through logind's `leds` brightness.

use std::path::{Path, PathBuf};

use derisk_login::backlight;

use super::{Change, brightness::step_level};

/// Where the kernel lists LED devices, including keyboard lights.
pub const LEDS_DIR: &str = "/sys/class/leds";

struct Led {
    name: String,
    max: u32,
    dir: PathBuf,
}

impl Led {
    fn brightness(&self) -> Option<u32> {
        read_u32(&self.dir.join("brightness"))
    }
}

fn read_u32(path: &Path) -> Option<u32> {
    std::fs::read_to_string(path).ok()?.trim().parse().ok()
}

/// The keyboard light in `class_dir`, if the machine has one.
fn find(class_dir: &Path) -> Option<Led> {
    let mut found = None;
    for entry in std::fs::read_dir(class_dir).ok()?.flatten() {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if !name.contains("kbd_backlight") {
            continue;
        }
        let dir = entry.path();
        let Some(max) = read_u32(&dir.join("max_brightness")).filter(|&m| m > 0) else {
            continue;
        };
        let led = Led { name, max, dir };
        if led.name.ends_with("kbd_backlight") {
            return Some(led);
        }
        found = Some(led);
    }
    found
}

/// The light's name, the level a key would set and the highest there is:
/// `down` of `Some` is a step, `None` is on or off.
#[must_use]
pub fn next(class_dir: &Path, down: Option<bool>) -> Option<(String, u32, u32)> {
    let led = find(class_dir)?;
    let current = led.brightness()?;
    let level = match down {
        Some(down) => step_level(current, led.max, down),
        None if current == 0 => led.max,
        None => 0,
    };
    Some((led.name, level, led.max))
}

pub(super) fn apply(down: Option<bool>) -> Result<Option<Change>, String> {
    let Some((name, level, max)) = next(Path::new(LEDS_DIR), down) else {
        return Ok(None);
    };
    backlight::set_kind("leds", &name, level)?;
    Ok(Some(Change::KeyboardLight(Change::percent(level, max))))
}
