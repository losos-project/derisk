//! Authenticating a user and checking their account.

use derisk_login::greetd::AuthMessageType;
use tracing::info;

use super::{
    Auth, Expired,
    conversation::Channel,
    ffi::{
        PAM_AUTH_ERR, PAM_CHANGE_EXPIRED_AUTHTOK, PAM_MAXTRIES, PAM_NEW_AUTHTOK_REQD, PAM_SUCCESS,
        pam_acct_mgmt, pam_authenticate, pam_chauthtok,
    },
    handle::Pam,
};

/// The reminder [`Expired::Remind`] sends.
const EXPIRED_REMINDER: &str =
    "Your password has expired. Change it in Settings, or you will be asked to at your next login.";

/// Runs PAM's authentication and account checks for `username` against
/// `service`, with `channel` answering its prompts. `expired` says what an
/// expired password means here. `tty` is the VT a login happens on.
pub(crate) fn authenticate(
    service: &str,
    username: &str,
    tty: Option<u32>,
    expired: Expired,
    channel: Box<dyn Channel>,
) -> Auth {
    let mut pam = match Pam::start(service, username, Some(channel)) {
        Ok(pam) => pam,
        Err(e) => return Auth::Error(e.to_string()),
    };
    if let Some(vt) = tty
        && let Err(e) = pam.set_tty(vt)
    {
        return Auth::Error(e);
    }
    // SAFETY: the handle is valid; the conversation lives in `pam`.
    let status = unsafe { pam_authenticate(pam.handle, 0) };
    let auth = pam.check("pam_authenticate", status);
    if let Some(ended) = ended(&pam) {
        return ended;
    }
    if let Err(e) = auth {
        // No name: a failed login's user name is whatever was typed, which
        // is sometimes the password typed into the wrong field.
        info!("authentication failed: {e}");
        return if matches!(status, PAM_AUTH_ERR | PAM_MAXTRIES) {
            Auth::Failed(e)
        } else {
            Auth::Error(e)
        };
    }
    // SAFETY: as above.
    let mut status = unsafe { pam_acct_mgmt(pam.handle, 0) };
    if status == PAM_NEW_AUTHTOK_REQD && expired == Expired::Remind {
        info!("the password has expired; unlocking anyway");
        let _ = pam
            .conv
            .ask(AuthMessageType::Error, EXPIRED_REMINDER.into());
        if let Some(ended) = ended(&pam) {
            return ended;
        }
        status = PAM_SUCCESS;
    } else if status == PAM_NEW_AUTHTOK_REQD {
        // The password expired (or an administrator asked for a new one):
        // the module has said so through the conversation, and now asks
        // for the new one. Only once that is set may the login go on.
        info!("the password has expired; asking for a new one");
        // SAFETY: as above.
        status = unsafe { pam_chauthtok(pam.handle, PAM_CHANGE_EXPIRED_AUTHTOK) };
        let changed = pam.check("pam_chauthtok", status);
        if let Some(ended) = ended(&pam) {
            return ended;
        }
        if let Err(e) = changed {
            return Auth::Failed(e);
        }
        info!("the password was changed");
        // SAFETY: as above.
        status = unsafe { pam_acct_mgmt(pam.handle, 0) };
    }
    if let Err(e) = pam.check("pam_acct_mgmt", status) {
        return Auth::Failed(e);
    }
    // The conversation is over; the session modules get no one to talk to,
    // and fail rather than block if one asks.
    pam.conv.channel = None;
    Auth::Ok(pam)
}

/// How the conversation ended early, if it did.
fn ended(pam: &Pam) -> Option<Auth> {
    let conv = &pam.conv;
    if conv.broken {
        Some(Auth::Broken)
    } else if conv.cancelled {
        Some(Auth::Cancelled)
    } else if conv.unexpected {
        Some(Auth::Error(
            "unexpected request during authentication".into(),
        ))
    } else {
        None
    }
}
