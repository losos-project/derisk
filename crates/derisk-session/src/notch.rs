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
mod tests {
    use super::*;

    #[test]
    fn only_the_built_in_display_has_the_notch() {
        let dir = env::temp_dir().join(format!("derisk-notch-{}", std::process::id()));
        let connect = |name: &str, status: &str| {
            fs::create_dir_all(dir.join(name)).unwrap();
            fs::write(dir.join(name).join("status"), status).unwrap();
        };
        connect("card1-eDP-1", "connected\n");
        connect("card1-HDMI-A-1", "disconnected\n");
        assert!(Notch::is_built_in_alone(&dir));
        connect("card1-HDMI-A-1", "connected\n");
        assert!(!Notch::is_built_in_alone(&dir));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_file_holds_thousandths() {
        let file = env::temp_dir().join(format!("derisk-notch-width-{}", std::process::id()));
        let read = |text: &str| {
            fs::write(&file, text).unwrap();
            Notch::read(&file)
        };
        assert_eq!(read("115"), Some(0.115));
        assert_eq!(read("0\n"), Some(0.0));
        assert_eq!(read("900"), None);
        assert_eq!(read("wide"), None);
        fs::remove_file(&file).unwrap();
    }
}
