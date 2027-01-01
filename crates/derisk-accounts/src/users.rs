//! The Users page: everyone with an account on this computer, adding and
//! removing people, their names, and who administers the machine.
//!
//! An account is a systemd-homed record ([`derisk_install::account`]), so
//! every change here is a `homectl` command, or LosOS Desktop's own in its
//! place ([`Accounts`]), run on the Sign-in page's worker ([`crate::signin`]).
//! polkit is asked before anyone's account but the caller's own name is made,
//! removed or changed, and derisk's polkit agent asks for an administrator's
//! password over the desktop; a standard user can open this page too and have
//! an administrator type theirs.
//!
//! An administrator is a member of `wheel`, which is how run0, polkit and
//! Flatpak know who administers the machine, the same as the account
//! first-boot setup makes. Someone else's home area is locked while they are
//! logged out, so their record is changed `--offline`: homed updates its
//! own copy and writes it into the home area at their next login.
//!
//! Each person's virtual machines live in their home area and run as their
//! own user services, so removing someone deletes their machines with it,
//! and homed refuses to remove a home area that is open. Someone signed in
//! behind Switch user is signed out first, on purpose and with a warning.

mod actions;
mod jobs;
mod new_person;
pub mod state;
mod userdb;

use derisk_words::t;
pub use jobs::Accounts;
pub use new_person::NewPerson;
pub use userdb::{group_members, parse_people};

/// Asks homed's password quality check whether it would take a new password
/// (`password`, for `user`), and says why not. The Settings library cannot
/// load libpwquality itself; the session hands this in
/// ([`set_password_check`]).
pub type PasswordCheck = fn(password: &str, user: &str) -> Option<String>;

static PASSWORD_CHECK: std::sync::OnceLock<PasswordCheck> = std::sync::OnceLock::new();

/// Lets the Users page say why homed would refuse a new person's password
/// while it is typed, as first-boot setup does. Without it the page judges
/// nothing and homed's refusal comes back when "Add" is pressed.
pub fn set_password_check(check: PasswordCheck) {
    let _ = PASSWORD_CHECK.set(check);
}

/// The `homectl` options that put a new account under the system's password
/// age policy, as first-boot setup makes its account. The policy's reader
/// lives in the session; it hands it in ([`set_password_age`]).
pub type PasswordAgeArgs = fn() -> Vec<String>;

static PASSWORD_AGE: std::sync::OnceLock<PasswordAgeArgs> = std::sync::OnceLock::new();

/// Makes new accounts under the system's password age policy. Without it an
/// account is made without one and the display manager brings its record up
/// to the policy at the first login.
pub fn set_password_age(args: PasswordAgeArgs) {
    let _ = PASSWORD_AGE.set(args);
}

/// The group whose members administer the machine.
pub const ADMIN_GROUP: &str = "wheel";

/// Someone with an account.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Person {
    /// The name they log in with.
    pub user_name: String,
    /// Their full name, or empty.
    pub real_name: String,
    /// Groups the record lists.
    pub groups: Vec<String>,
    /// Whether they administer the machine.
    pub admin: bool,
    /// Whether homed keeps the account, so this page can change it.
    pub homed: bool,
    /// Whether their home area is open: they are signed in, or homed is
    /// still opening or closing it. homed will not remove it then.
    pub in_use: bool,
}

impl Person {
    /// What to call them: the full name, or the user name without one.
    #[must_use]
    pub fn display_name(&self) -> &str {
        if self.real_name.trim().is_empty() {
            &self.user_name
        } else {
            &self.real_name
        }
    }

    /// The letter on their picture.
    #[must_use]
    pub fn initial(&self) -> String {
        self.display_name()
            .chars()
            .next()
            .map(|c| c.to_uppercase().collect())
            .unwrap_or_default()
    }

    /// The groups their record should list once `admin` is set: theirs,
    /// with [`ADMIN_GROUP`] added or taken out.
    #[must_use]
    pub fn groups_with_admin(&self, admin: bool) -> Vec<String> {
        let mut groups: Vec<String> = self
            .groups
            .iter()
            .filter(|g| g.as_str() != ADMIN_GROUP)
            .cloned()
            .collect();
        if admin {
            groups.insert(0, ADMIN_GROUP.to_owned());
        }
        groups
    }
}

/// Why `person` cannot stop administering the machine (they are the last
/// administrator), or `None`. Without one nobody could install updates,
/// change the system or add anyone again.
#[must_use]
pub fn last_admin(people: &[Person], person: &Person) -> Option<&'static str> {
    let admins = people.iter().filter(|p| p.admin).count();
    (person.admin && admins <= 1).then_some(t!(
        "This is the only administrator. Make someone else one first."
    ))
}
