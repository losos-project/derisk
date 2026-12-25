//! What derisk's polkit authentication dialog shows, and the helper's
//! protocol it is fed from.
//!
//! polkit asks the session's agent to authenticate someone before it allows
//! an action: run0, an app installing for every user, enrolling a
//! fingerprint. The agent never checks a password itself. It connects to
//! `polkit-agent-helper-1` (socket-activated as root), names the user and
//! the request's cookie, and relays what PAM's `polkit-1` stack asks; the
//! helper answers polkitd itself. So the dialog asks whatever that stack
//! asks, in order: the fingerprint reader first when the person enrolled a
//! finger, then a password or a security key's PIN, and a verification code
//! where the stack has one. An expired password cannot be changed here: the
//! helper refuses it, and the dialog keeps what PAM said about it.
//!
//! This is the dialog's state, kept free of D-Bus, sockets and drawing so it
//! is tested on its own; `derisk session` holds the conversation and draws
//! it.

mod helper;

pub use helper::{HelperLine, compress};

use crate::greetd::{Ask, Notice};

/// Someone polkit accepts as authenticating the request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
    /// Their user ID.
    pub uid: u32,
    /// Their user name, which is what the helper is told.
    pub name: String,
}

/// Picks who is asked first: the person at the desktop when polkit accepts
/// them (an action that only needs them to prove it is them, or an
/// administrator acting as themselves), else the first administrator.
#[must_use]
pub fn pick(identities: &[Identity], user: &str) -> usize {
    identities
        .iter()
        .position(|identity| identity.name == user)
        .unwrap_or(0)
}

/// What the dialog shows for one request.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AuthDialog {
    /// What the app wants to do, in its own words (polkit's message).
    pub message: String,
    /// polkit's action ID, shown under the details.
    pub action: String,
    /// Who may authenticate, and which of them is.
    pub identities: Vec<Identity>,
    /// Index into `identities`.
    pub chosen: usize,
    /// What is typed into the field.
    pub answer: String,
    prompt: Option<(String, bool)>,
    notice: Option<Notice>,
    /// Whether an answer went out and the helper has not said more.
    waiting: bool,
}

impl AuthDialog {
    /// A dialog for `message`, asking `identities[chosen]`.
    #[must_use]
    pub fn new(message: &str, action: &str, identities: Vec<Identity>, chosen: usize) -> Self {
        Self {
            message: message.to_owned(),
            action: action.to_owned(),
            chosen: chosen.min(identities.len().saturating_sub(1)),
            identities,
            ..Self::default()
        }
    }

    /// Whom the field authenticates.
    #[must_use]
    pub fn who(&self) -> Option<&Identity> {
        self.identities.get(self.chosen)
    }

    /// Applies one line from the helper. `Success` and `Failure` end the
    /// conversation; the agent decides what follows (see
    /// [`AuthDialog::failed`]).
    pub fn apply(&mut self, line: &HelperLine) {
        match line {
            HelperLine::Prompt { text, echo } => {
                self.prompt = Some((text.clone(), *echo));
                self.waiting = false;
            }
            HelperLine::Info(text) => {
                self.notice = Some(Notice {
                    text: text.clone(),
                    error: false,
                });
            }
            HelperLine::Error(text) => {
                self.notice = Some(Notice {
                    text: text.clone(),
                    error: true,
                });
            }
            HelperLine::Success | HelperLine::Failure => {
                self.prompt = None;
                self.waiting = false;
            }
        }
    }

    /// PAM refused what was typed; the agent starts over with the same
    /// person, who is told why: in PAM's words when it said something was
    /// wrong since, such as that the password expired.
    pub fn failed(&mut self) {
        let text = match self.ask() {
            Some(Ask::NewPassword) => "The new password was not accepted, try again",
            Some(Ask::Code) => "Wrong password or code, try again",
            Some(Ask::Pin) => "Wrong PIN, try again",
            _ => "Wrong password, try again",
        };
        if !self.notice.as_ref().is_some_and(|notice| notice.error) {
            self.notice = Some(Notice {
                text: text.to_owned(),
                error: true,
            });
        }
        self.prompt = None;
        self.answer.clear();
        self.waiting = false;
    }

    /// Asks someone else: the conversation starts over for them.
    pub fn choose(&mut self, index: usize) -> bool {
        if index >= self.identities.len() || index == self.chosen {
            return false;
        }
        self.chosen = index;
        self.prompt = None;
        self.notice = None;
        self.answer.clear();
        self.waiting = false;
        true
    }

    /// What PAM asks for now, if it asks for anything.
    #[must_use]
    pub fn ask(&self) -> Option<Ask> {
        self.prompt.as_ref().map(|(text, _)| Ask::of(text))
    }

    /// Whether the field takes typing: PAM asked and nothing is on its way.
    #[must_use]
    pub fn editable(&self) -> bool {
        self.prompt.is_some() && !self.waiting
    }

    /// Whether what is typed is hidden.
    #[must_use]
    pub fn secret(&self) -> bool {
        self.prompt.as_ref().is_none_or(|(_, echo)| !echo)
    }

    /// Takes what was typed, to send to the helper.
    pub fn submit(&mut self) -> Option<String> {
        if !self.editable() {
            return None;
        }
        self.waiting = true;
        // What was said before is about an earlier answer.
        self.notice = None;
        Some(std::mem::take(&mut self.answer))
    }

    /// The field's placeholder.
    #[must_use]
    pub fn hint(&self) -> &str {
        match (&self.prompt, self.ask()) {
            (Some(_), Some(Ask::Code)) => "Verification code",
            (Some(_), Some(Ask::Pin)) => "Security key PIN",
            (Some(_), Some(Ask::NewPassword)) => "New password",
            (Some((_, false)), _) => "Password",
            (Some((text, true)), _) => text.trim().trim_end_matches(':'),
            (None, _) => "",
        }
    }

    /// The line under the field: PAM's last message, else what to do.
    #[must_use]
    pub fn status(&self) -> (&str, bool) {
        if let Some(notice) = &self.notice {
            return (&notice.text, notice.error);
        }
        let text = match (&self.prompt, self.ask()) {
            _ if self.waiting => "Checking…",
            (None, _) => "Starting…",
            (Some(_), Some(Ask::NewPassword)) => "Your password expired; choose a new one",
            (Some(_), Some(Ask::Code)) => "Enter the code from your authenticator app",
            (Some(_), Some(Ask::Pin)) => "Enter your security key's PIN",
            (Some(_), _) => "Enter the password to allow this",
        };
        (text, false)
    }
}
