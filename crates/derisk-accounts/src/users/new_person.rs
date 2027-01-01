//! The person being added, checked as they are typed.

use derisk_install::account;
use derisk_words::t;

use crate::signin;

/// The person being added, as typed.
#[derive(Clone, Default, Eq, PartialEq)]
pub struct NewPerson {
    /// Their full name.
    pub real_name: String,
    /// The name they will log in with: derived from the full name until
    /// it is typed.
    pub user_name: String,
    /// Whether the user name was typed rather than derived.
    pub user_name_edited: bool,
    /// The password they will log in with first.
    pub password: String,
    /// The password again.
    pub confirm: String,
    /// Whether they will administer the machine.
    pub admin: bool,
    /// Why homed would refuse the password, from [`crate::users::set_password_check`].
    pub weakness: Option<String>,
}

impl std::fmt::Debug for NewPerson {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // No passwords in debug output.
        f.debug_struct("NewPerson")
            .field("real_name", &self.real_name)
            .field("user_name", &self.user_name)
            .field("admin", &self.admin)
            .finish_non_exhaustive()
    }
}

impl NewPerson {
    /// Sets the full name and, until a user name is typed, the user name
    /// derived from it.
    pub fn set_real_name(&mut self, real_name: String) {
        if !self.user_name_edited {
            self.user_name = account::user_name_for(&real_name);
        }
        self.real_name = real_name;
    }

    /// What is wrong so far, in a sentence, or `None` when the account can
    /// be made. `taken` are the user names that exist.
    pub fn problem<'a>(&'a self, taken: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
        if self.real_name.trim().is_empty() {
            return Some(t!("Enter their name."));
        }
        if self.real_name.contains([':', '\n']) {
            return Some(t!("A name cannot contain a colon or a line break."));
        }
        if let Some(problem) = account::user_name_problem(&self.user_name) {
            return Some(problem);
        }
        if taken.into_iter().any(|name| name == self.user_name) {
            return Some(t!("Someone has that user name already. Choose another."));
        }
        if self.password.is_empty() {
            return Some(t!("Choose a password for them."));
        }
        if let Some(weakness) = &self.weakness {
            return Some(weakness);
        }
        if self.password != self.confirm {
            return Some(t!("The passwords do not match."));
        }
        None
    }

    pub(crate) fn wipe(&mut self) {
        signin::wipe(&mut self.password);
        signin::wipe(&mut self.confirm);
        *self = Self::default();
    }
}
