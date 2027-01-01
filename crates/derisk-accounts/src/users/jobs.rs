//! The commands that change people's accounts.
//!
//! `LosOS` Desktop lets nobody but root hand homed a user record, and has a
//! command of its own for an administrator that takes a name, a password and
//! a role (`losos-admin-call call losos-account`). Elsewhere it is homectl.

use super::{ADMIN_GROUP, NewPerson, PASSWORD_AGE, Person};
use crate::signin::Job;
use derisk_words::t;

/// Who makes the changes homed wants an administrator for.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Accounts {
    /// `losos-account`, which picks the groups and the password age itself.
    Losos,
    /// `homectl`.
    Homectl,
}

impl Accounts {
    /// Where `losos-account` answers, on a system that has it.
    const SOCKET: &str = "/run/losos-admin-call/losos-account.sock";

    /// This system's.
    #[must_use]
    pub fn here() -> Self {
        if derisk_sys::fs::exists(Self::SOCKET) {
            Self::Losos
        } else {
            Self::Homectl
        }
    }

    /// Makes an account for `new`; homectl puts it in the groups `extra`
    /// names beside [`ADMIN_GROUP`] when they administer the machine. The
    /// password goes on standard input, or through `NEWPASSWORD`, which
    /// homectl reads instead of asking.
    #[must_use]
    pub fn create(self, new: &NewPerson, extra: &[String]) -> Job {
        let label = t!("Adding the account");
        let real_name = new.real_name.trim();
        if self == Self::Losos {
            return Job {
                label,
                argv: Self::losos(&["create", &new.user_name, Self::role(new.admin)]),
                input: format!("{real_name}\n{}\n", new.password),
                ..Job::default()
            };
        }
        let groups: Vec<&str> = new
            .admin
            .then_some(ADMIN_GROUP)
            .into_iter()
            .chain(extra.iter().map(String::as_str))
            .collect();
        let mut argv = vec![
            "homectl".into(),
            "create".into(),
            new.user_name.clone(),
            format!("--real-name={real_name}"),
        ];
        // An empty --member-of= would be read as "no groups" anyway; leaving
        // it out keeps the command line what someone would type.
        if !groups.is_empty() {
            argv.push(format!("--member-of={}", groups.join(",")));
        }
        argv.extend(PASSWORD_AGE.get().map(|args| args()).unwrap_or_default());
        Job {
            label,
            argv,
            env: vec![("NEWPASSWORD".into(), new.password.clone())],
            ..Job::default()
        }
    }

    /// Changes `user`'s full name to `real_name`. homed lets `me` change
    /// their own, so that is homectl's everywhere.
    #[must_use]
    pub fn rename(self, user: &str, me: &str, real_name: &str) -> Job {
        let label = t!("Changing the name");
        let real_name = real_name.trim();
        if self == Self::Losos && user != me {
            return Job {
                label,
                argv: Self::losos(&["rename", user]),
                input: format!("{real_name}\n"),
                ..Job::default()
            };
        }
        Self::update(user, me, label, format!("--real-name={real_name}"))
    }

    /// Makes `person` an administrator, or takes it away.
    #[must_use]
    pub fn set_admin(self, person: &Person, me: &str, admin: bool) -> Job {
        let label = if admin {
            t!("Making them an administrator")
        } else {
            t!("Making them a standard user")
        };
        if self == Self::Losos {
            return Job {
                label,
                argv: Self::losos(&[Self::role(admin), &person.user_name]),
                ..Job::default()
            };
        }
        let groups = person.groups_with_admin(admin).join(",");
        Self::update(
            &person.user_name,
            me,
            label,
            format!("--member-of={groups}"),
        )
    }

    /// What `losos-account` calls someone who administers the machine, or
    /// does not.
    fn role(admin: bool) -> &'static str {
        if admin { "administrator" } else { "standard" }
    }

    fn losos(args: &[&str]) -> Vec<String> {
        ["losos-admin-call", "call", "losos-account"]
            .iter()
            .chain(args)
            .map(ToString::to_string)
            .collect()
    }

    /// `homectl update` for `user` with `option`. Someone else's home area
    /// is locked, so their change goes to homed's copy of the record
    /// (`--offline`) and into the home area at their next login; one's own
    /// is open, and changes in place.
    fn update(user: &str, me: &str, label: &'static str, option: String) -> Job {
        let mut argv = vec!["homectl".into(), "update".into(), user.into()];
        if user != me {
            argv.push("--offline".into());
        }
        argv.push(option);
        Job {
            label,
            argv,
            ..Job::default()
        }
    }

    /// Removes `user`'s account and their home area with every file in it.
    /// That hands homed no record, so it is homectl's everywhere.
    #[must_use]
    pub fn remove(user: &str) -> Job {
        Job {
            label: t!("Removing the account"),
            argv: vec!["homectl".into(), "remove".into(), user.into()],
            ..Job::default()
        }
    }

    /// Ends every session `user` has, which closes their apps and their
    /// virtual machines and closes their home area, so it can be removed.
    #[must_use]
    pub fn sign_out(user: &str) -> Job {
        Job {
            label: t!("Signing them out"),
            argv: vec!["loginctl".into(), "terminate-user".into(), user.into()],
            env: vec![("SYSTEMD_BUS_TIMEOUT".into(), "2min".into())],
            ..Job::default()
        }
    }
}

#[cfg(test)]
mod tests;
