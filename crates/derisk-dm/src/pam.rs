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

use std::{
    ffi::{CStr, c_char},
    ptr,
};

use derisk_login::greetd::Response;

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
    // SAFETY: zero bytes are valid UTF-8.
    unsafe { secret.as_bytes_mut() }.fill(0);
}

/// The user the process runs as.
pub fn current_user() -> Option<String> {
    // SAFETY: getuid cannot fail. getpwuid_r writes into `entry` and `buf`,
    // and `name` is read only while `buf` is alive.
    unsafe {
        let mut entry: libc::passwd = std::mem::zeroed();
        let mut buf = vec![0 as c_char; 4096];
        let mut result = ptr::null_mut();
        let status = libc::getpwuid_r(
            libc::getuid(),
            &raw mut entry,
            buf.as_mut_ptr(),
            buf.len(),
            &raw mut result,
        );
        if status != 0 || result.is_null() || entry.pw_name.is_null() {
            return None;
        }
        CStr::from_ptr(entry.pw_name)
            .to_str()
            .ok()
            .map(str::to_owned)
    }
}
