//! Authenticating a user and checking their account.

use derisk_pam::{Conversation as _, Error, Status, Style};
use derisk_words::{Words, mark};
use tracing::info;

use super::{
    Auth, Expired, Pam,
    conversation::{Channel, Conversation},
};

/// The reminder [`Expired::Remind`] sends.
const EXPIRED_REMINDER: &str = mark!(
    "Your password has expired. Change it in Settings, or you will be asked to at your next login."
);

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
    let mut pam = match Pam::start(service, username, Conversation::new(Some(channel))) {
        Ok(pam) => pam,
        Err(e) => return Auth::Error(e.to_string()),
    };
    if let Some(vt) = tty
        && let Err(e) = pam.set_tty(&format!("tty{vt}"))
    {
        return Auth::Error(e.to_string());
    }
    let auth = pam.authenticate();
    if let Some(ended) = ended(&pam) {
        return ended;
    }
    if let Err(e) = auth {
        // No name: a failed login's user name is whatever was typed, which
        // is sometimes the password typed into the wrong field.
        info!("authentication failed: {e}");
        return if matches!(e.status(), Some(Status::AuthError | Status::MaxTries)) {
            Auth::Failed(e.to_string())
        } else {
            Auth::Error(e.to_string())
        };
    }
    let mut account = pam.check_account();
    if has_expired(&account) && expired == Expired::Remind {
        info!("the password has expired; unlocking anyway");
        pam.end_as_success();
        let _ = pam
            .conversation_mut()
            .ask(Style::Error, Words::of(EXPIRED_REMINDER));
        if let Some(ended) = ended(&pam) {
            return ended;
        }
        account = Ok(());
    } else if has_expired(&account) {
        // The password expired (or an administrator asked for a new one):
        // the module has said so through the conversation, and now asks
        // for the new one. Only once that is set may the login go on.
        info!("the password has expired; asking for a new one");
        let changed = pam.change_expired_token();
        if let Some(ended) = ended(&pam) {
            return ended;
        }
        if let Err(e) = changed {
            return Auth::Failed(e.to_string());
        }
        info!("the password was changed");
        account = pam.check_account();
    }
    if let Err(e) = account {
        return Auth::Failed(e.to_string());
    }
    // The conversation is over; the session modules get no one to talk to,
    // and fail rather than block if one asks.
    pam.conversation_mut().hang_up();
    Auth::Ok(pam)
}

/// Whether the account check found nothing wrong but the password's age.
fn has_expired(account: &Result<(), Error>) -> bool {
    account
        .as_ref()
        .is_err_and(|e| e.status() == Some(Status::NewTokenRequired))
}

/// How the conversation ended early, if it did.
fn ended(pam: &Pam) -> Option<Auth> {
    let conversation = pam.conversation();
    if conversation.broken {
        Some(Auth::Broken)
    } else if conversation.cancelled {
        Some(Auth::Cancelled)
    } else if conversation.unexpected {
        Some(Auth::Error(
            "unexpected request during authentication".into(),
        ))
    } else {
        None
    }
}
