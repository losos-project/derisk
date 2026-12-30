//! What the caller answers PAM's questions with.

use std::ffi::c_int;

use zeroize::Zeroizing;

/// What kind of message a module sends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// A question whose answer must not be shown, such as a password.
    Secret,
    /// A question whose answer may be shown while it is typed.
    Visible,
    /// Something went wrong; there is nothing to answer.
    Error,
    /// Something to tell the person; there is nothing to answer.
    Info,
}

impl Style {
    /// The style of a `pam_message`. One that Linux-PAM adds later is shown
    /// as information, because this crate does not know how to answer it.
    pub(crate) fn of(raw: c_int) -> Self {
        match raw {
            1 => Self::Secret,
            2 => Self::Visible,
            3 => Self::Error,
            _ => Self::Info,
        }
    }

    /// Whether the module waits for an answer.
    pub(crate) fn is_question(self) -> bool {
        matches!(self, Self::Secret | Self::Visible)
    }
}

/// Whoever answers PAM's questions.
pub trait Conversation {
    /// Gives the person one message and returns their answer. The answer to
    /// a message that is no question is not used.
    ///
    /// `None` ends the conversation: the module gets `PAM_CONV_ERR`, and the
    /// call that was running fails. An answer with a NUL byte in it reaches
    /// the module as an empty one, because C cannot represent it.
    fn ask(&mut self, style: Style, text: &str) -> Option<Zeroizing<String>>;
}
