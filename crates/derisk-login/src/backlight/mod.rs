//! Dimming the screen while a password is typed, on a display with a
//! backlight.
//!
//! Someone looking over a shoulder reads a dark screen less easily, so the
//! lock screen, the login screen and the polkit dialog turn the backlight
//! down from the first character of a password until the field has stayed
//! empty for [`HOLD`] or the prompt is gone, then put it back where it was.
//! The panel's own light is what changes, so only a display with a
//! backlight (`/sys/class/backlight`, as laptops have) dims; on
//! one without, such as a desktop's monitor, nothing happens.
//!
//! The brightness goes through logind's `SetBrightness` on the caller's own
//! session, which lets the session's user change it without root, the same
//! way systemd-backlight and every desktop's brightness keys do.

use std::{
    path::{Path, PathBuf},
    time::Duration,
};

/// Where the kernel lists backlights.
pub const CLASS_DIR: &str = "/sys/class/backlight";

/// How long the field stays empty before the brightness comes back, so a
/// wrong password and the next try don't flash the screen bright between
/// them.
pub const HOLD: Duration = Duration::from_secs(3);

/// The share of the panel's range the screen dims to: dark enough to be hard
/// to read from the side, light enough to type by.
const DIM_SHARE: u32 = 15;

/// A display's backlight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backlight {
    /// Its name under [`CLASS_DIR`], which logind takes.
    pub name: String,
    /// Its brightest level.
    pub max: u32,
    dir: PathBuf,
}

impl Backlight {
    /// The level it was last set to; `None` when it cannot be read.
    #[must_use]
    pub fn brightness(&self) -> Option<u32> {
        read_u32(&self.dir.join("brightness"))
    }
}

fn read_u32(path: &Path) -> Option<u32> {
    std::fs::read_to_string(path).ok()?.trim().parse().ok()
}

/// The backlight in `class_dir` that controls the panel, if there is one.
/// The kernel can list several for one panel; as systemd-backlight and
/// every desktop do, the firmware's interface wins over the platform
/// driver's, and that over the GPU's raw register.
#[must_use]
pub fn find(class_dir: &Path) -> Option<Backlight> {
    let rank = |kind: &str| match kind {
        "firmware" => 0,
        "platform" => 1,
        "raw" => 2,
        _ => 3,
    };
    std::fs::read_dir(class_dir)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let dir = entry.path();
            let max = read_u32(&dir.join("max_brightness")).filter(|&m| m > 0)?;
            let kind = std::fs::read_to_string(dir.join("type")).unwrap_or_default();
            let name = entry.file_name().into_string().ok()?;
            Some((rank(kind.trim()), Backlight { name, max, dir }))
        })
        .min_by(|(a, x), (b, y)| a.cmp(b).then_with(|| x.name.cmp(&y.name)))
        .map(|(_, backlight)| backlight)
}

/// The level to dim to from `current`: [`DIM_SHARE`] of `max`, never
/// brighter than it already is and never off.
#[must_use]
pub fn dim_level(current: u32, max: u32) -> u32 {
    (max.saturating_mul(DIM_SHARE) / 100).max(1).min(current)
}

/// `busctl` arguments that set backlight `name` to `value` through logind,
/// on the caller's own session.
#[must_use]
pub fn set_brightness_argv(name: &str, value: u32) -> Vec<String> {
    set_kind_argv("backlight", name, value)
}

/// `busctl` arguments that set a logind brightness device: `backlight` for
/// the panel, `leds` for a keyboard light.
#[must_use]
pub fn set_kind_argv(kind: &str, name: &str, value: u32) -> Vec<String> {
    [
        "busctl",
        "--system",
        "call",
        "org.freedesktop.login1",
        "/org/freedesktop/login1/session/auto",
        "org.freedesktop.login1.Session",
        "SetBrightness",
        "ssu",
        kind,
        name,
        &value.to_string(),
    ]
    .map(str::to_owned)
    .to_vec()
}

/// Sets backlight `name` to `level` through logind.
///
/// # Errors
/// Says why not: the session is not active, logind refused, or `busctl` is missing.
pub fn set(name: &str, level: u32) -> Result<(), String> {
    set_kind("backlight", name, level)
}

/// Sets logind brightness device `name` of `kind` to `level`.
///
/// # Errors
/// Says why not: the session is not active, logind refused, or `busctl` is missing.
pub fn set_kind(kind: &str, name: &str, level: u32) -> Result<(), String> {
    let argv = set_kind_argv(kind, name, level);
    let output = std::process::Command::new(&argv[0])
        .args(&argv[1..])
        .output()
        .map_err(|e| e.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
    }
}

mod dim;

pub use dim::{Field, PasswordDim};

#[cfg(test)]
mod tests;
