//! Why a PAM call failed.

use std::ffi::{NulError, c_int};

/// What Linux-PAM returned for a call that failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// `PAM_AUTH_ERR`: the answers were wrong.
    AuthError,
    /// `PAM_MAXTRIES`: the answers were wrong too often.
    MaxTries,
    /// `PAM_NEW_AUTHTOK_REQD`: the password has expired.
    NewTokenRequired,
    /// Any other status, as Linux-PAM numbers them.
    Other(c_int),
}

impl Status {
    pub(crate) fn of(raw: c_int) -> Self {
        match raw {
            7 => Self::AuthError,
            11 => Self::MaxTries,
            12 => Self::NewTokenRequired,
            other => Self::Other(other),
        }
    }
}

/// Why a transaction could not start, or a call on it failed.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A string with a NUL byte in it cannot be given to C.
    #[error(transparent)]
    Nul(#[from] NulError),
    /// The transaction did not start, so there is no text for the status.
    #[error("pam_start failed ({0})")]
    Start(c_int),
    /// A call on the transaction failed.
    #[error("{call}: {text}")]
    Call {
        /// The function of libpam that failed.
        call: &'static str,
        /// What it returned.
        status: Status,
        /// Linux-PAM's own words for the status.
        text: String,
    },
}

impl Error {
    /// What libpam returned, for a call on a transaction.
    #[must_use]
    pub fn status(&self) -> Option<Status> {
        match self {
            Self::Call { status, .. } => Some(*status),
            Self::Nul(_) | Self::Start(_) => None,
        }
    }
}
