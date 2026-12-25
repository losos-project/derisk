//! PAM, for the display manager and the lock screen.
//!
//! This is where derisk calls C directly, which is why it lives in the
//! binary and not in the library (`#![forbid(unsafe_code)]`). Both callers
//! hold the same conversation: [`authenticate`] runs `pam_authenticate` and
//! `pam_acct_mgmt` for a user and relays every PAM message over greetd's
//! protocol to whoever draws the screen, so whatever the system's stack asks
//! for -- a password, a security key's PIN and touch through
//! `pam_systemd_home`, a verification code through `pam_google_authenticator`,
//! a finger through `pam_fprintd` -- reaches the person, and an expired
//! password is changed in the same conversation before the login goes on.
//!
//! `derisk display-manager` serves the greeter this way as root; the lock
//! screen runs `derisk auth` ([`crate::auth`]) as the session's user and
//! talks to it the same way over a pipe.

mod check;
mod conversation;
mod ffi;
mod handle;

use derisk_login::greetd::Response;
use nix::unistd::{Uid, User, getuid};
use zeroize::Zeroize;

pub(crate) use check::authenticate;
pub use derisk_login::conversation::SERVICE;
pub(crate) use ffi::pam_acct_mgmt;
pub(crate) use handle::Pam;

/// How an authentication ended.
pub(crate) enum Auth {
    /// Accepted; the handle is ready for a session (or simply done, for an
    /// unlock).
    Ok(Pam),
    /// The other side cancelled.
    Cancelled,
    /// PAM refused what was answered; asking again may work.
    Failed(String),
    /// PAM could not authenticate at all (no reader, a timeout, a broken
    /// stack); asking again at once would fail the same way.
    Error(String),
    /// The channel broke.
    Broken,
}

impl Auth {
    /// greetd's answer for everything but `Ok` and `Broken`. A refusal is
    /// `auth_error`, which a greeter answers by asking again; anything else
    /// is `error`, which it shows and stops on.
    pub(crate) fn response(&self) -> Option<Response> {
        match self {
            Self::Cancelled => Some(Response::Success),
            Self::Failed(description) => Some(Response::Error {
                error_type: "auth_error".into(),
                description: description.clone(),
            }),
            Self::Error(description) => Some(Response::Error {
                error_type: "error".into(),
                description: description.clone(),
            }),
            Self::Ok(_) | Self::Broken => None,
        }
    }
}

/// What to do when the account checks say the password has expired.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Expired {
    /// Ask for a new one in the same conversation, as login(1) does, and let
    /// the account in only once it is set: logging in.
    Change,
    /// Let the account in and say so: unlocking a session that is already
    /// running. The person proved who they are; refusing them their own
    /// session over a date would lock them out of it for good wherever the
    /// stack cannot change a password unprivileged (`pam_unix` can't), and the
    /// next login asks for the change anyway.
    Remind,
}

/// Overwrites a secret's bytes before the allocation is freed.
pub fn wipe(secret: &mut str) {
    secret.zeroize();
}

/// The user the process runs as.
#[must_use]
pub fn current_user() -> Option<String> {
    user_name(getuid().as_raw())
}

/// The name NSS has for `uid`; homed's users come from its NSS module, so
/// they are found too.
#[must_use]
pub fn user_name(uid: u32) -> Option<String> {
    let name = User::from_uid(Uid::from_raw(uid)).ok()??.name;
    // nix leaves a missing name empty and puts U+FFFD where one is not
    // UTF-8. Neither is this user's name, so PAM must not be asked for it.
    let whole = !name.is_empty() && !name.contains(char::REPLACEMENT_CHARACTER);
    whole.then_some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wiped_secret_is_zeros_to_its_end() {
        let mut secret = "correct hörse".to_owned();
        let length = secret.len();
        wipe(&mut secret);
        assert_eq!(secret.as_bytes(), vec![0; length]);
    }

    #[test]
    fn a_uid_has_the_name_nss_gives_it() {
        assert_eq!(user_name(0).as_deref(), Some("root"));
        assert_eq!(user_name(3_999_999_999), None);
        assert_eq!(current_user(), user_name(getuid().as_raw()));
    }
}
