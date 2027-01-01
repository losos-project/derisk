//! What a PAM prompt asks for, and the words the field and the line under
//! it have for it.

use super::{Login, Phase};
use derisk_words::{Words, t};

/// What a PAM prompt asks for, read from its text, so the field's hint and
/// the line under it can say it in words rather than echo the module.
///
/// The texts are the modules' own: `pam_unix` and `pam_systemd_home` ask for a
/// "Password" and, when it has expired, a "New password"; `pam_systemd_home`
/// asks for a "Security token PIN" before a FIDO2 key unlocks the home; and
/// `pam_google_authenticator` asks for a "Verification code".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// The account's password (or the current one, before a change).
    Password,
    /// A new password, or the same one again, after it expired.
    NewPassword,
    /// A one-time code from an authenticator app.
    Code,
    /// A security key's PIN.
    Pin,
    /// Anything else; the prompt's own text is shown.
    Other,
}

impl Ask {
    /// What `prompt` asks for.
    #[must_use]
    pub fn of(prompt: &str) -> Self {
        let p = prompt.to_lowercase();
        if p.contains("new password") || p.contains("retype") {
            Self::NewPassword
        } else if p.contains("verification code")
            || p.contains("one-time")
            || p.contains("authenticator")
        {
            Self::Code
        } else if p.contains("pin") {
            Self::Pin
        } else if p.contains("password") {
            Self::Password
        } else {
            Self::Other
        }
    }
}

impl Login {
    /// What to say when PAM refused: the stack fails as a whole, so with a
    /// code or a new password in the round the message names both.
    pub(super) fn wrong(&self) -> &'static str {
        if self.asked.contains(&Ask::NewPassword) {
            t!("The new password was not accepted, try again")
        } else if self.asked.contains(&Ask::Code) {
            t!("Wrong password or code, try again")
        } else if self.asked.contains(&Ask::Pin) && !self.asked.contains(&Ask::Password) {
            t!("Wrong PIN, try again")
        } else {
            t!("Wrong password, try again")
        }
    }

    /// The hint in the field.
    #[must_use]
    pub fn hint(&self) -> &str {
        match (&self.phase, self.ask()) {
            (Phase::Prompt { .. }, Some(Ask::Code)) => t!("Verification code"),
            (Phase::Prompt { .. }, Some(Ask::Pin)) => t!("PIN"),
            (Phase::Prompt { text, .. }, _) if !text.is_empty() => {
                // PAM asks in English, whatever language is spoken here.
                let text = text.trim_end_matches(':');
                Words::known(text).unwrap_or(text)
            }
            (Phase::Prompt { secret: true, .. }, _) => t!("Password"),
            (Phase::Prompt { .. }, _) => t!("Answer"),
            (Phase::User, _) if self.unlock => t!("Press Enter to try again"),
            _ => t!("User name"),
        }
    }

    /// The line under the field when there is no notice.
    #[must_use]
    pub fn status(&self) -> &'static str {
        match (&self.phase, self.ask()) {
            (Phase::User, _) if self.unlock => t!("Press Enter to try again"),
            (Phase::User, _) => t!("Enter yours to log in"),
            (Phase::Waiting | Phase::Cancelling { .. }, _) => t!("Checking…"),
            (Phase::Prompt { .. }, Some(Ask::NewPassword)) => t!("Choose it now"),
            (Phase::Prompt { .. }, Some(Ask::Code)) => {
                t!("Your authenticator app has it")
            }
            (Phase::Prompt { .. }, Some(Ask::Pin)) => t!("Enter it and touch the key"),
            (Phase::Prompt { secret: true, .. }, _) if self.unlock => {
                t!("Enter it to unlock")
            }
            (Phase::Prompt { secret: true, .. }, _) => t!("Enter it to log in"),
            (Phase::Prompt { .. }, _) if self.unlock => t!("Answer to unlock"),
            (Phase::Prompt { .. }, _) => t!("Press Escape to log in as someone else"),
            (Phase::Starting | Phase::Started, _) if self.unlock => t!("Unlocking…"),
            (Phase::Starting | Phase::Started, _) => t!("Starting your session…"),
        }
    }
}
