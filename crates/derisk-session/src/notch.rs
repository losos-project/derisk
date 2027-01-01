//! The display's notch, as the system found it out.

use std::{env, fs, path::Path};

/// The file `$DERISK_NOTCH` names, where the system keeps what it found out
/// about the built-in display.
pub struct Notch;

impl Notch {
    /// The notch's share of the display's width. 0 without one, and while
    /// another display is connected, which may be the one in use.
    pub fn share() -> f32 {
        env::var_os("DERISK_NOTCH")
            .filter(|_| Self::is_built_in_alone(Path::new("/sys/class/drm")))
            .and_then(|file| Self::read(Path::new(&file)))
            .unwrap_or_default()
    }

    /// The file holds thousandths of the display's width.
    fn read(file: &Path) -> Option<f32> {
        let share: u16 = fs::read_to_string(file).ok()?.trim().parse().ok()?;
        (share < 500).then(|| f32::from(share) / 1000.0)
    }

    /// Whether no display is connected that is not built in. The kernel
    /// names a connector after its kind, such as `card1-eDP-1`.
    fn is_built_in_alone(connectors: &Path) -> bool {
        let connected = fs::read_dir(connectors).into_iter().flatten().flatten();
        connected
            .filter(|connector| {
                fs::read_to_string(connector.path().join("status"))
                    .is_ok_and(|status| status.trim() == "connected")
            })
            .all(|connector| {
                let name = connector.file_name().to_string_lossy().into_owned();
                ["-eDP-", "-LVDS-", "-DSI-"]
                    .iter()
                    .any(|kind| name.contains(kind))
            })
    }
}

#[cfg(test)]
mod tests;
