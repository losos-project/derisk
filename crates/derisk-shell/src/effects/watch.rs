//! Following the settings file, so what the Settings app writes applies live.

use std::{
    path::{Path, PathBuf},
    time::SystemTime,
};

use derisk_settings_model::Settings;

/// Reloads the settings when the file changes, so the Settings app applies
/// live.
#[derive(Debug)]
pub struct SettingsWatch {
    path: Option<PathBuf>,
    modified: Option<SystemTime>,
    loaded: bool,
    current: Settings,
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
