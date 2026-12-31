//! derisk Settings: [`SettingsApp`], the app that edits
//! [`derisk_settings_model::Settings`], which `derisk-gpui-settings` draws.
//!
//! The pages about accounts are in `derisk-accounts`, and those about the
//! machine in `derisk-system-settings`.

#![deny(missing_docs)]

mod access;
pub mod flatpak;
mod graphics;
mod notice;
mod page;
pub mod privacy;
mod saving;
pub mod stuck;

use std::{path::PathBuf, time::Duration};

use derisk_accounts::{signin, users};
use derisk_settings_model::{Settings, choice};
use derisk_system_settings::{backup, system};
pub use graphics::GraphicsApp;
use mcsapi_ui::Error;
pub use notice::Notice;
pub use page::Page;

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
    /// The apps of the Graphics card page, read when it first shows.
    drawing: Option<Vec<GraphicsApp>>,
    signin: signin::state::SigninUi,
    users: users::state::UsersUi,
    system: system::state::SystemUi,
    backup: backup::state::BackupUi,
    /// Theme IDs offered on the Appearance page, read once when opened.
    themes: Vec<String>,
    /// Which choice screens are on, read once when opened.
    policy: choice::Policy,
    /// Where the system's privacy policy is, read once when opened.
    notice: Notice,
    /// The choice screens' lists, built when first shown.
    choice: Option<choice::ChoiceUi>,
    /// Time spent at the desktop, read when the Appearance page first shows.
    familiar: Option<Duration>,
}

impl SettingsApp {
    /// Reads Flatpak apps from `dirs` instead of the standard places.
    #[must_use]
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
    #[must_use]
    pub fn with_policy(mut self, policy: choice::Policy) -> Self {
        self.policy = policy;
        self
    }

    /// Whether `page` is in the sidebar: every page but Default apps, which
    /// shows only once the policy turns a choice screen on.
    #[must_use]
    pub fn listed(&self, page: Page) -> bool {
        page != Page::DefaultApps || self.policy.any()
    }

    /// Takes the system's privacy policy from `notice`, not from the system.
    #[must_use]
    pub fn with_notice(mut self, notice: Notice) -> Self {
        self.notice = notice;
        self
    }

    /// Where the system's privacy policy is.
    #[must_use]
    pub fn notice(&self) -> &Notice {
        &self.notice
    }

    /// The file being edited.
    #[must_use]
    pub fn path(&self) -> Option<&std::path::Path> {
        self.path.as_deref()
    }

    /// Whether there are unsaved changes.
    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.settings != self.saved
    }

    /// The latest status or error message.
    #[must_use]
    pub fn status(&self) -> Option<&str> {
        self.status.as_deref()
    }

    /// The error or warning the app is showing, with its causes and
    /// documentation.
    #[must_use]
    pub fn error(&self) -> Option<&Error> {
        self.error.as_ref()
    }
}
