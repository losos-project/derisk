//! Following the settings file and the touchscreens, so that a change of either
//! applies live.

use std::{
    path::{Path, PathBuf},
    time::SystemTime,
};

use derisk_settings_model::Settings;
use derisk_sys::Touchscreens;

/// Reloads the settings when the file changes, so the Settings app applies
/// live. Knows the touchscreens too, which set the sizes.
#[derive(Debug)]
pub struct SettingsWatch {
    path: Option<PathBuf>,
    modified: Option<SystemTime>,
    loaded: bool,
    current: Settings,
    touch: Touchscreens,
}

impl SettingsWatch {
    /// Watches `path`, usually [`derisk_settings_model::default_path`].
    #[must_use]
    pub fn new(path: Option<PathBuf>) -> Self {
        Self {
            path,
            modified: None,
            loaded: false,
            current: Settings::default(),
            touch: Touchscreens::default(),
        }
    }

    /// The watched file.
    #[must_use]
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// The settings from the last [`SettingsWatch::poll`] that returned
    /// some, or the defaults before that.
    #[must_use]
    pub fn current(&self) -> &Settings {
        &self.current
    }

    /// Whether a touchscreen was connected at the last look.
    #[must_use]
    pub fn touchscreen(&self) -> bool {
        self.touch.connected()
    }

    /// Looks for touchscreens again. True when the answer is another one.
    pub fn poll_touchscreen(&mut self) -> bool {
        self.touch.poll()
    }

    /// The settings on the first call and whenever the file's modification
    /// time changes (including when it appears or goes away), else `None`.
    pub fn poll(&mut self) -> Option<Settings> {
        let Some(path) = &self.path else {
            self.current = Settings::default();
            return (!std::mem::replace(&mut self.loaded, true)).then(Settings::default);
        };
        let modified = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        if self.loaded && modified == self.modified {
            return None;
        }
        let (settings, _) = Settings::load(path).ok()?;
        self.loaded = true;
        self.modified = modified;
        self.current = settings.clone();
        Some(settings)
    }
}
