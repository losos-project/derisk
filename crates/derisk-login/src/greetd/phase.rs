//! Where a login stands, and what it says under the field.

/// Where the conversation is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Asking who is logging in.
    User,
    /// A request is with greetd.
    Waiting,
    /// PAM asked a question; the answer goes in [`Login::answer`](super::Login::answer).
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
    /// [`unlock`](super::Login::unlock), PAM accepted and the screen may unlock.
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
