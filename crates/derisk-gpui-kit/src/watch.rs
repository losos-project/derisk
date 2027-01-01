//! The desktop theme, as the settings file and the screen say it.

use std::{
    path::PathBuf,
    time::{Duration, SystemTime},
};

use derisk_settings_model::Settings;
use derisk_sys::Touchscreens;
use gpui::App;
use mcsapi_theme::{Library, Theme};

use crate::theme::install;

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

/// Follows the theme chosen in the settings file. Without a touchscreen it is
/// the compact one.
#[derive(Debug)]
pub struct ThemeWatch {
    path: Option<PathBuf>,
    library: Library,
    seen: Seen,
    touch: Touchscreens,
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
            touch: Touchscreens::default(),
        }
    }

    /// The default theme, where nobody has signed in and there are no
    /// settings to follow.
    #[must_use]
    pub fn unset() -> Self {
        Self::new(None, Library::new([]))
    }

    /// Takes `touch` for the computer's touchscreens.
    #[must_use]
    pub fn on(mut self, touch: Touchscreens) -> Self {
        self.touch = touch;
        self
    }

    /// The theme the settings choose now.
    #[must_use]
    pub fn theme(&self) -> Theme {
        let settings = self
            .path
            .as_deref()
            .and_then(|path| Settings::load(path).ok())
            .map_or_default(|(settings, _)| settings);
        let theme = settings.theme_spec(&self.library).0;
        if self.touch.connected() {
            theme
        } else {
            theme.compact()
        }
    }

    /// The theme on the first call and whenever the settings file's
    /// modification time changes (including when it appears or goes away)
    /// or a touchscreen comes or goes, else `None`.
    pub fn poll(&mut self) -> Option<Theme> {
        let modified = self.path.as_deref().and_then(|path| {
            derisk_sys::fs::metadata(path)
                .and_then(|m| m.modified())
                .ok()
        });
        let now = modified.map_or(Seen::NoFile, Seen::File);
        let touch = self.touch.poll();
        if self.seen == now && !touch {
            return None;
        }
        self.seen = now;
        Some(self.theme())
    }
}

impl ThemeWatch {
    /// Draws with the theme this finds, and looks again about once a second:
    /// settings are a file, and a touchscreen can be plugged in.
    pub fn follow(mut self, cx: &mut App) {
        install(self.poll().unwrap_or_default(), cx);
        cx.spawn(async move |cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                // The process ends with the app, so the loop needs no exit.
                if let Some(theme) = self.poll() {
                    cx.update(|cx| install(theme, cx));
                }
            }
        })
        .detach();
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
mod tests;
