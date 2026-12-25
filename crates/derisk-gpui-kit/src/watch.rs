//! The desktop theme, as the settings file says it.

use std::{path::PathBuf, time::SystemTime};

use derisk_settings_model::Settings;
use mcsapi_theme::{Library, Theme};

/// What the last look at the settings file found.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Seen {
    /// Nobody looked yet.
    Nothing,
    /// No file, or one without a modification time.
    NoFile,
    /// The file, as it was changed then.
    File(SystemTime),
}

/// Follows the theme chosen in the settings file.
#[derive(Debug)]
pub struct ThemeWatch {
    path: Option<PathBuf>,
    library: Library,
    seen: Seen,
}

impl ThemeWatch {
    /// Watches the settings at `path` (usually
    /// [`derisk_settings_model::default_path`]), loading themes from `library`.
    #[must_use]
    pub fn new(path: Option<PathBuf>, library: Library) -> Self {
        Self {
            path,
            library,
            seen: Seen::Nothing,
        }
    }

    /// The theme the settings choose now.
    #[must_use]
    pub fn theme(&self) -> Theme {
        let settings = self
            .path
            .as_deref()
            .and_then(|path| Settings::load(path).ok())
            .map(|(settings, _)| settings)
            .unwrap_or_default();
        settings.theme_spec(&self.library).0
    }

    /// The theme on the first call and whenever the settings file's
    /// modification time changes (including when it appears or goes away),
    /// else `None`.
    pub fn poll(&mut self) -> Option<Theme> {
        let modified = self.path.as_deref().and_then(|path| {
            derisk_sys::fs::metadata(path)
                .and_then(|m| m.modified())
                .ok()
        });
        let now = modified.map_or(Seen::NoFile, Seen::File);
        if self.seen == now {
            return None;
        }
        self.seen = now;
        Some(self.theme())
    }
}

impl Default for ThemeWatch {
    /// The user's settings and theme files.
    fn default() -> Self {
        Self::new(
            derisk_settings_model::default_path(),
            Library::xdg("derisk"),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_settings_file() {
        let dir = std::env::temp_dir().join(format!("derisk-gpui-watch-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.conf");
        let mut watch = ThemeWatch::new(Some(path.clone()), Library::new([dir.clone()]));
        assert_eq!(watch.poll(), Some(Theme::dark()));
        assert_eq!(watch.poll(), None);

        std::fs::write(&path, "appearance.scheme = light\n").unwrap();
        let theme = watch.poll().expect("the file appeared");
        assert_eq!(theme.scheme, mcsapi_theme::Scheme::Light);
        assert_eq!(watch.poll(), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
