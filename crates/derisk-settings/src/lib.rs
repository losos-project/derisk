//! derisk Settings: appearance, desktop, input, notification, and power
//! preferences, stored as `key = value` lines in
//! `$XDG_CONFIG_HOME/derisk/settings.conf`.
//!
//! [`Settings`] is the model the shell and other apps read; [`SettingsApp`]
//! is the app that edits it, which `derisk-gpui` draws.
//!
//! ```
//! use derisk_settings::{Accent, Settings};
//!
//! let (settings, warnings) = Settings::parse("appearance.accent = sky\nbogus = 1\n");
//! assert_eq!(settings.appearance.accent, Accent::Sky);
//! assert_eq!(warnings.len(), 1);
//! assert_eq!(Settings::parse(&settings.to_text()).0, settings);
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod access;
mod admin;
mod assistant;
pub mod backup;
pub mod bluetooth;
mod candidates;
pub mod choice;
#[cfg(not(target_family = "wasm"))]
pub mod encrypted_dns;
pub mod familiarity;
pub mod flatpak;
mod model;
#[cfg(not(target_family = "wasm"))]
pub mod network;
mod page;
pub mod privacy;
pub mod profiles;
mod saving;
#[cfg(not(target_family = "wasm"))]
pub mod schizo;
mod shortcuts;
pub mod signin;
mod skydive;
pub mod stuck;
pub mod system;
mod thumbs;
mod totp;
pub mod users;

use std::{path::PathBuf, time::Duration};

pub use assistant::{AssistantPrefs, model_name, model_server_url};
pub use candidates::{IMAGE_EXTENSIONS, candidates, wallpaper_dirs};
use mcsapi_ui::Error;
pub use model::{
    Accent, Appearance, BarPosition, ColorScheme, Defaults, DesktopPrefs, FileSearch, Fit, Input,
    Layout, LowPower, MachinePrefs, Notifications, PanelOpacity, Power, Privacy, PrivacyDisplay,
    Profile, Rgb, Settings, ThemeId, TopBar, Vrr, Wallpaper, WallpaperKind, Warning, WindowStyle,
    default_path, machine_name, web_background_url,
};
pub use page::Page;
pub use shortcuts::{Chord, Group, KeyName, Keys, Resolved, Shortcut, Shortcuts};
pub use skydive::{ActionSpeed, PillPlace, SkydivePrefs};
pub use thumbs::{Thumbnail, thumbnail_rgba};

/// The Settings app.
#[derive(Debug)]
pub struct SettingsApp {
    path: Option<PathBuf>,
    saved: Settings,
    /// The settings being edited; saved with [`SettingsApp::save`].
    pub settings: Settings,
    /// The visible page.
    pub page: Page,
    status: Option<String>,
    error: Option<Error>,
    privacy: privacy::state::PrivacyUi,
    signin: signin::state::SigninUi,
    users: users::state::UsersUi,
    system: system::state::SystemUi,
    backup: backup::state::BackupUi,
    /// Theme IDs offered on the Appearance page, read once when opened.
    themes: Vec<String>,
    /// Which choice screens are on, read once when opened.
    policy: choice::Policy,
    /// The choice screens' lists, built when first shown.
    choice: Option<choice::ChoiceUi>,
    /// Time spent at the desktop, read when the Appearance page first shows.
    familiar: Option<Duration>,
}

impl SettingsApp {
    /// Reads Flatpak apps from `dirs` instead of the standard places.
    pub fn with_flatpak_dirs(mut self, dirs: flatpak::Dirs) -> Self {
        self.privacy = privacy::state::PrivacyUi::with_dirs(dirs);
        self
    }

    /// Opens the Privacy page on one Flatpak app's permissions.
    pub fn show_flatpak_app(&mut self, id: &str) {
        self.page = Page::Privacy;
        self.privacy.select(id);
    }

    /// Shows the choice screens as `policy` says, instead of the policy file.
    pub fn with_policy(mut self, policy: choice::Policy) -> Self {
        self.policy = policy;
        self
    }

    /// Whether `page` is in the sidebar: every page but Default apps, which
    /// shows only once the policy turns a choice screen on.
    pub fn listed(&self, page: Page) -> bool {
        page != Page::DefaultApps || self.policy.any()
    }

    /// The file being edited.
    pub fn path(&self) -> Option<&std::path::Path> {
        self.path.as_deref()
    }

    /// Whether there are unsaved changes.
    pub fn is_dirty(&self) -> bool {
        self.settings != self.saved
    }

    /// The latest status or error message.
    pub fn status(&self) -> Option<&str> {
        self.status.as_deref()
    }

    /// The error or warning the app is showing, with its causes and
    /// documentation.
    pub fn error(&self) -> Option<&Error> {
        self.error.as_ref()
    }
}
