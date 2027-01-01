//! What the setup asks for: the first account, and everything chosen.

use derisk_install::account::{user_name_for, user_name_problem};
use derisk_words::t;

use crate::password_age::PasswordAge;

/// The first account, as typed.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Account {
    /// The full name, as others see it.
    pub real_name: String,
    /// The user name, which logging in uses.
    pub user_name: String,
    /// The password.
    pub password: String,
    /// The password again.
    pub confirm: String,
    /// Whether the user name was typed rather than derived from the full
    /// name; once it was, the full name stops changing it.
    pub user_name_edited: bool,
    /// Why homed's quality check would refuse the password, set by whoever
    /// can ask libpwquality (`derisk setup`); `None` when it would take it
    /// or nobody asked.
    pub weakness: Option<String>,
}

impl Account {
    /// Sets the full name and, until someone types a user name of their
    /// own, the user name derived from it.
    pub fn set_real_name(&mut self, real_name: String) {
        if !self.user_name_edited {
            self.user_name = user_name_for(&real_name);
        }
        self.real_name = real_name;
    }

    /// What is wrong with the account so far, in a sentence, or `None` when
    /// it can be created.
    #[must_use]
    pub fn problem(&self) -> Option<&str> {
        if self.real_name.trim().is_empty() {
            return Some(t!("Enter your name."));
        }
        if self.real_name.contains([':', '\n']) {
            return Some(t!("Your name cannot contain a colon or a line break."));
        }
        if let Some(problem) = user_name_problem(&self.user_name) {
            return Some(problem);
        }
        if self.password.is_empty() {
            return Some(t!("Choose a password."));
        }
        // Before the confirmation, so a weak password is said while it is
        // typed the first time.
        if let Some(weakness) = &self.weakness {
            return Some(weakness);
        }
        if self.password != self.confirm {
            return Some(t!("The passwords do not match."));
        }
        None
    }
}

/// Everything the setup asks for.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Choices {
    /// The locale, such as `de_DE.UTF-8`.
    pub locale: String,
    /// The XKB layout, such as `de`.
    pub layout: String,
    /// The layout's XKB variant, such as `qwerty`; empty for none.
    pub variant: String,
    /// The time zone, such as `Europe/Berlin`.
    pub time_zone: String,
    /// The first account.
    pub account: Account,
    /// How often the system wants passwords changed
    /// ([`crate::password_age`]); the account is created under it.
    pub password_age: PasswordAge,
    /// The groups beyond `wheel` the account joins: those of
    /// [`derisk_install::account::DEVICE_GROUPS`] the system has ([`derisk_install::account::device_groups`]).
    pub groups: Vec<String>,
}
