//! Turning the touchpad off and on, through the kernel's `inhibited` file.

use std::path::Path;

use super::Change;

/// Where the kernel lists input devices.
pub const DEVICES: &str = "/proc/bus/input/devices";
/// Where each event node has a `device/inhibited` file.
pub const CLASS_INPUT: &str = "/sys/class/input";

/// The `eventN` handler of the first touchpad in `devices`.
#[must_use]
pub fn touchpad_event(devices: &str) -> Option<&str> {
    for record in devices.split("\n\n") {
        let name = field(record, "N: Name=").map(unquote)?;
        if !name.to_ascii_lowercase().contains("touchpad") {
            continue;
        }
        let handlers = field(record, "H: Handlers=")?;
        if let Some(event) = handlers.split_whitespace().find(|h| h.starts_with("event")) {
            return Some(event);
        }
    }
    None
}

fn field<'a>(record: &'a str, prefix: &str) -> Option<&'a str> {
    record.lines().find_map(|line| line.strip_prefix(prefix))
}

fn unquote(value: &str) -> &str {
    value.trim().trim_matches('"')
}

/// Sets the touchpad in `class_input` named by `devices`: `None` flips it.
/// Returns whether it is on afterwards.
///
/// # Errors
/// The `inhibited` file could not be read or written.
pub fn set_touchpad(
    devices: &str,
    class_input: &Path,
    on: Option<bool>,
) -> Result<Option<bool>, String> {
    let Some(event) = touchpad_event(devices) else {
        return Ok(None);
    };
    let path = class_input.join(event).join("device").join("inhibited");
    let inhibited = std::fs::read_to_string(&path)
        .map_err(|e| e.to_string())?
        .trim()
        == "1";
    let enabled = !inhibited;
    let want = on.unwrap_or(!enabled);
    if want != enabled {
        let value = if want { "0" } else { "1" };
        std::fs::write(&path, value).map_err(|e| e.to_string())?;
    }
    Ok(Some(want))
}

pub(super) fn apply(on: Option<bool>) -> Result<Option<Change>, String> {
    let devices = std::fs::read_to_string(DEVICES).unwrap_or_default();
    let now = set_touchpad(&devices, Path::new(CLASS_INPUT), on)?;
    Ok(now.map(Change::Touchpad))
}
