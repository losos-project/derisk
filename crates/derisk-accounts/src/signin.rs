//! The Sign-in page: the password and when it expires, fingerprints,
//! verification codes, and security keys.
//!
//! Everything here applies at once, like the Privacy page's Flatpak
//! permissions, because none of it is derisk's own setting: the password
//! and security keys live in the person's systemd-homed record (changed with
//! `homectl`, which homed lets an owner do to their own account), the
//! fingerprints in fprintd (`fprintd-enroll`), and the codes' secret in
//! `~/.google_authenticator` ([`crate::totp`]). The commands run on a
//! worker thread, each line they print shown as it comes, so a reader
//! asking for the next touch or a key asking to be tapped is seen while it
//! waits.
//!
//! What the system asks for at login is the system's to decide (its PAM
//! stack); this page only sets up what the person brings.

use std::time::UNIX_EPOCH;

mod actions;
mod fingerprint;
mod job;
pub mod state;

pub use fingerprint::{
    FINGERS, Reader, delete_fingerprints, enroll, enroll_message, finger_label, parse_fprintd_list,
};
pub use job::Job;
pub(crate) use job::{Running, spawn};
pub(crate) use state::wipe;

/// Changes `user`'s password from `current` to `new`.
#[must_use]
pub fn change_password(user: &str, current: &str, new: &str) -> Job {
    Job {
        label: "Changing the password",
        argv: vec!["homectl".into(), "passwd".into(), user.into()],
        env: vec![
            ("PASSWORD".into(), current.into()),
            ("NEWPASSWORD".into(), new.into()),
        ],
        ..Job::default()
    }
}

/// Makes the security key plugged in now the one that unlocks `user`'s
/// account, with `pin` when it has one. homectl replaces any key set up
/// before: it enrolls the list it is given.
#[must_use]
pub fn set_up_key(user: &str, password: &str, pin: &str) -> Job {
    let mut env = vec![("PASSWORD".into(), password.into())];
    if !pin.is_empty() {
        env.push(("PIN".into(), pin.into()));
    }
    Job {
        label: "Setting up the security key",
        argv: vec![
            "homectl".into(),
            "update".into(),
            user.into(),
            "--fido2-device=auto".into(),
            // No terminal to ask on: a missing PIN fails with a message
            // instead of waiting for one.
            "--no-ask-password".into(),
        ],
        env,
        ..Job::default()
    }
}

/// Removes every security key from `user`'s account.
#[must_use]
pub fn remove_keys(user: &str, password: &str) -> Job {
    Job {
        label: "Removing security keys",
        argv: vec![
            "homectl".into(),
            "update".into(),
            user.into(),
            "--fido2-device=".into(),
            "--no-ask-password".into(),
        ],
        env: vec![("PASSWORD".into(), password.into())],
        ..Job::default()
    }
}

/// What the person's homed record says, for this page.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Account {
    /// Whether homed knows the account; the password and security key
    /// sections need it.
    pub homed: bool,
    /// Security keys that unlock it.
    pub keys: usize,
    /// When the password expires.
    pub expiry: Option<Expiry>,
}

/// Where a password stands.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Expiry {
    /// No maximum age is set.
    Never,
    /// It expires in this many whole days (0: within a day).
    InDays(u64),
    /// It has expired; the next login asks for a new one.
    Expired,
}

const DAY_USEC: u64 = 24 * 60 * 60 * 1_000_000;

impl Account {
    /// Reads `homectl inspect --json=short` output at `now_usec`
    /// (microseconds since the epoch, homed's unit).
    pub fn parse(json: &str, now_usec: u64) -> Self {
        let Ok(record) = serde_json::from_str::<serde_json::Value>(json) else {
            return Self::default();
        };
        if record.get("userName").is_none() {
            return Self::default();
        }
        let field = |name: &str| record.get(name).and_then(serde_json::Value::as_u64);
        let expiry = match (
            field("passwordChangeMaxUSec"),
            field("lastPasswordChangeUSec"),
        ) {
            (Some(max), Some(changed)) if max != u64::MAX => {
                let ends = changed.saturating_add(max);
                if ends <= now_usec {
                    Expiry::Expired
                } else {
                    Expiry::InDays((ends - now_usec) / DAY_USEC)
                }
            }
            _ => Expiry::Never,
        };
        Self {
            homed: true,
            keys: record
                .get("fido2HmacCredential")
                .and_then(serde_json::Value::as_array)
                .map_or(0, Vec::len),
            expiry: Some(expiry),
        }
    }
}

pub(crate) fn now() -> std::time::Duration {
    derisk_sys::time::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets_go_in_the_environment() {
        let job = change_password("ada", &"o".repeat(6), &"n".repeat(6));
        assert_eq!(job.argv, ["homectl", "passwd", "ada"]);
        assert!(job.argv.iter().all(|a| !a.contains("oooooo")));
        assert_eq!(job.env[1], ("NEWPASSWORD".to_owned(), "n".repeat(6)));

        let key = set_up_key("ada", &"p".repeat(6), "");
        assert_eq!(
            key.argv,
            [
                "homectl",
                "update",
                "ada",
                "--fido2-device=auto",
                "--no-ask-password"
            ]
        );
        assert_eq!(key.env.len(), 1, "no PIN, no PIN variable");
        // Built rather than written out, like the password above: a
        // literal passed as a password reads to CodeQL as a real one.
        let (password, pin) = ("x".repeat(8), "1".repeat(4));
        assert_eq!(set_up_key("ada", &password, &pin).env[1].0, "PIN");
        assert_eq!(remove_keys("ada", &password).argv[3], "--fido2-device=");
    }

    #[test]
    fn records_say_when_the_password_expires() {
        let record = format!(
            r#"{{"userName":"ada","passwordChangeMaxUSec":{},"lastPasswordChangeUSec":{},"fido2HmacCredential":["a","b"]}}"#,
            10 * DAY_USEC,
            100 * DAY_USEC
        );
        let at = |day: u64| Account::parse(&record, day * DAY_USEC);
        assert_eq!(at(100).expiry, Some(Expiry::InDays(10)));
        assert_eq!(at(109).expiry, Some(Expiry::InDays(1)));
        assert_eq!(at(110).expiry, Some(Expiry::Expired));
        assert_eq!(at(100).keys, 2);
        assert!(at(100).homed);
        let plain = Account::parse(r#"{"userName":"ada"}"#, 0);
        assert_eq!(plain.expiry, Some(Expiry::Never));
        assert_eq!(Account::parse("", 0), Account::default());
    }
}
