//! What the view reads from the app and changes in it.

use derisk_words::{mark, t};
use std::time::Duration;

use crate::{Page, SettingsApp};
use derisk_settings_model::familiarity;

impl SettingsApp {
    /// The theme IDs offered on the Appearance page, read when it opened.
    #[must_use]
    pub fn themes(&self) -> &[String] {
        &self.themes
    }

    /// Time spent at the desktop, read from its file the first time asked.
    pub fn familiar(&mut self) -> Duration {
        *self.familiar.get_or_insert_with(|| {
            familiarity::default_path()
                .map(|path| familiarity::read(&path))
                .unwrap_or_default()
        })
    }

    /// Forgets the time spent at the desktop, so its motion starts at full
    /// length again. A file that cannot be reset is reported in the status.
    pub fn start_familiarity_over(&mut self) {
        if let Some(path) = familiarity::default_path()
            && let Err(error) = familiarity::reset(&path)
        {
            self.status = Some(t!("Could not start over: %{error}", error));
        }
        self.familiar = Some(Duration::ZERO);
    }

    /// Shows `status` on the action bar.
    pub fn set_status(&mut self, status: impl Into<String>) {
        self.status = Some(status.into());
    }

    /// Closes the error dialog, and the status line that repeated it.
    pub fn dismiss_error(&mut self) {
        self.error = None;
        self.status = None;
    }
}

impl Page {
    /// The sidebar's sections, in order. A page missing from the list the app
    /// shows (a choice screen the policy leaves off) is skipped, and so is a
    /// section left empty.
    pub const SECTIONS: [(&'static str, &'static [Self]); 4] = [
        (
            mark!("Personalize"),
            &[
                Self::Appearance,
                Self::Wallpaper,
                Self::TopBar,
                Self::Calendars,
                Self::Desktop,
                Self::Assistant,
            ],
        ),
        (
            mark!("Devices"),
            &[
                Self::Input,
                Self::Shortcuts,
                Self::Network,
                Self::Bluetooth,
                Self::Phones,
                Self::Printers,
            ],
        ),
        (
            mark!("Security"),
            &[Self::Privacy, Self::SignIn, Self::Users],
        ),
        (
            mark!("System"),
            &[
                Self::Notifications,
                Self::Power,
                Self::Graphics,
                Self::Backups,
                Self::DefaultApps,
                Self::System,
                Self::About,
            ],
        ),
    ];

    /// The page a desktop action of Settings (`privacy`, `sign-in`, ...)
    /// opens, if the action is one.
    #[must_use]
    pub fn from_action(action: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|page| page.action() == action)
    }

    /// The name of the page's desktop action.
    #[must_use]
    pub const fn action(self) -> &'static str {
        match self {
            Self::Appearance => "appearance",
            Self::Wallpaper => "wallpaper",
            Self::TopBar => "top-bar",
            Self::Calendars => "calendars",
            Self::Desktop => "desktop",
            Self::Assistant => "assistant",
            Self::Input => "input",
            Self::Shortcuts => "shortcuts",
            Self::Network => "network",
            Self::Bluetooth => "bluetooth",
            Self::Phones => "phones",
            Self::Printers => "printers",
            Self::Privacy => "privacy",
            Self::SignIn => "sign-in",
            Self::Users => "users",
            Self::Notifications => "notifications",
            Self::Power => "power",
            Self::Graphics => "graphics",
            Self::Backups => "backups",
            Self::DefaultApps => "default-apps",
            Self::System => "system",
            Self::About => "about",
        }
    }
}

impl SettingsApp {
    /// The Privacy page's Flatpak state.
    pub fn privacy_ui(&mut self) -> &mut crate::privacy::state::PrivacyUi {
        &mut self.privacy
    }

    /// The Sign-in page's state.
    pub fn signin_ui(&mut self) -> &mut derisk_accounts::signin::state::SigninUi {
        &mut self.signin
    }
}

impl SettingsApp {
    /// The Users page's state.
    pub fn users_ui(&mut self) -> &mut derisk_accounts::users::state::UsersUi {
        &mut self.users
    }
}

impl SettingsApp {
    /// The Backups page's state.
    pub fn backup_ui(&mut self) -> &mut derisk_system_settings::backup::state::BackupUi {
        &mut self.backup
    }
}

impl SettingsApp {
    /// Which choice screens are on.
    #[must_use]
    pub fn policy(&self) -> derisk_settings_model::choice::Policy {
        self.policy
    }

    /// The choice screens' lists, built when first asked for.
    pub fn choice_ui(&mut self) -> &mut derisk_settings_model::choice::ChoiceUi {
        self.choice
            .get_or_insert_with(derisk_settings_model::choice::ChoiceUi::default)
    }
}

impl SettingsApp {
    /// The System page's state.
    pub fn system_ui(&mut self) -> &mut derisk_system_settings::system::state::SystemUi {
        &mut self.system
    }
}
