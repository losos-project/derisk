//! Logging in through greetd, for `derisk greeter`.
//!
//! greetd (<https://git.sr.ht/~kennylevinsen/greetd>) is the display manager:
//! it owns PAM, opens the logind session and starts the user's session once
//! the greeter exits. The greeter only holds the conversation, over the Unix
//! socket in `$GREETD_SOCK`: each message is JSON preceded by its length as a
//! native-endian `u32`, and every request gets exactly one response.
//!
//! `derisk display-manager` serves the same protocol to the same greeter, so
//! the greeter runs unchanged under either; the server half is
//! [`read_request`] and [`write_response`].
//!
//! [`Login`] is that conversation as a state machine, kept free of sockets
//! and drawing so it can be tested: the host feeds it what the user typed and
//! what greetd answered, and sends whatever request it returns.

mod ask;
mod protocol;
mod respond;

pub use ask::Ask;
pub use protocol::{
    AuthMessageType, Request, Response, read_request, read_response, write_request, write_response,
};

/// Where the conversation is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Asking who is logging in.
    User,
    /// A request is with greetd.
    Waiting,
    /// PAM asked a question; the answer goes in [`Login::answer`].
    Prompt {
        /// Whether to hide what is typed.
        secret: bool,
        /// PAM's prompt, such as "Password: ".
        text: String,
    },
    /// Authenticated; asked greetd to start the session.
    Starting,
    /// Cancelling greetd's session; `retry` asks again for the same user
    /// once that is done, after a wrong password.
    Cancelling {
        /// Whether to start over for the same user.
        retry: bool,
    },
    /// greetd will start the session when the greeter exits; for an
    /// [`unlock`](Login::unlock), PAM accepted and the screen may unlock.
    Started,
}

/// A line under the field: PAM's info, or what went wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    /// The text.
    pub text: String,
    /// Whether it reports a failure.
    pub error: bool,
}

/// The greeter's side of a greetd login.
#[derive(Debug)]
pub struct Login {
    /// Who is logging in.
    pub username: String,
    /// The answer being typed to PAM's prompt.
    pub answer: String,
    phase: Phase,
    notice: Option<Notice>,
    cmd: Vec<String>,
    env: Vec<String>,
    /// Unlocking a session that is already running: authenticated is done,
    /// with no session to start.
    unlock: bool,
    /// What PAM asked for since the last `create_session`, to say which
    /// answer was wrong.
    asked: Vec<Ask>,
}

impl Login {
    /// A login that starts `cmd` with `env` once authenticated, with
    /// `username` filled in.
    #[must_use]
    pub fn new(username: String, cmd: Vec<String>, env: Vec<String>) -> Self {
        Self {
            username,
            answer: String::new(),
            phase: Phase::User,
            notice: None,
            cmd,
            env,
            unlock: false,
            asked: Vec::new(),
        }
    }

    /// A conversation that unlocks `username`'s running session: it never
    /// asks who is logging in, and ends at [`Phase::Started`] once PAM
    /// accepts, without a session to start.
    #[must_use]
    pub fn unlock(username: String) -> Self {
        Self {
            unlock: true,
            ..Self::new(username, Vec::new(), Vec::new())
        }
    }

    /// Whether this conversation unlocks a running session.
    #[must_use]
    pub fn is_unlock(&self) -> bool {
        self.unlock
    }

    /// What the current prompt asks for, if PAM is asking.
    #[must_use]
    pub fn ask(&self) -> Option<Ask> {
        match &self.phase {
            Phase::Prompt { text, .. } => Some(Ask::of(text)),
            _ => None,
        }
    }

    /// Where the conversation is.
    #[must_use]
    pub fn phase(&self) -> &Phase {
        &self.phase
    }

    /// The line to show under the field, if any.
    #[must_use]
    pub fn notice(&self) -> Option<&Notice> {
        self.notice.as_ref()
    }

    /// Whether the user can type: picking a user, or answering a prompt.
    #[must_use]
    pub fn editable(&self) -> bool {
        matches!(self.phase, Phase::User | Phase::Prompt { .. })
    }

    /// Enter in the field. Returns the request to send, or `None` when there
    /// is nothing to send yet.
    pub fn submit(&mut self) -> Option<Request> {
        match self.phase {
            Phase::User => {
                let username = self.username.trim().to_owned();
                if username.is_empty() {
                    return None;
                }
                self.username.clone_from(&username);
                self.notice = None;
                self.asked.clear();
                self.phase = Phase::Waiting;
                Some(Request::CreateSession { username })
            }
            Phase::Prompt { .. } => {
                self.phase = Phase::Waiting;
                Some(Request::PostAuthMessageResponse {
                    response: Some(std::mem::take(&mut self.answer)),
                })
            }
            _ => None,
        }
    }

    /// Escape: back to picking a user. Returns the request that abandons
    /// greetd's session, when there is one to abandon.
    pub fn back(&mut self) -> Option<Request> {
        match self.phase {
            Phase::Prompt { .. } => {
                self.answer.clear();
                self.notice = None;
                self.phase = Phase::Cancelling { retry: false };
                Some(Request::CancelSession)
            }
            _ => None,
        }
    }

    /// Shows `text` under the field until the next attempt, as an error
    /// when `error`: for what the greeter did itself, such as switching to
    /// a session that is running already.
    pub fn tell(&mut self, text: impl Into<String>, error: bool) {
        self.notice = Some(Notice {
            text: text.into(),
            error,
        });
    }

    /// The request could not be sent or answered: greetd is gone.
    pub fn disconnected(&mut self, error: &str) {
        self.answer.clear();
        self.notice = Some(Notice {
            text: format!("lost greetd: {error}"),
            error: true,
        });
        self.phase = Phase::User;
    }
}

#[cfg(test)]
mod tests;
