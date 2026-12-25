//! The session's polkit authentication agent.
//!
//! polkit decides whether a process may do something; when its answer is
//! "only after someone authenticates" (run0, installing an app for every
//! user, enrolling a fingerprint), it asks the agent registered for the
//! caller's session. Without one it simply refuses. `derisk session`
//! registers itself for its logind session on the system bus and shows each
//! request as a dialog over the desktop ([`derisk::polkit`]).
//!
//! The agent never sees whether a password is right. For each attempt it
//! connects to `polkit-agent-helper-1` on `/run/polkit/agent-helper.socket`
//! (socket-activated as root; NixOS no longer installs it setuid), names the
//! user and the request's cookie, and relays what PAM's `polkit-1` stack
//! asks and what the person types. The helper tells polkitd itself when
//! PAM accepts, then says `SUCCESS`; the agent only returns from
//! `BeginAuthentication` after that, which is what polkitd waits for.
//!
//! D-Bus runs on its own thread with a small tokio runtime, so a slow bus
//! never holds up a frame. The dialog lives in the [`Session`], which the
//! thread updates through the compositor's [`Remote`]; what the person does
//! comes back on a channel per request.
//!
//! [`Remote`]: mcsapi_compositor::Remote
//! [`Session`]: crate::host::Session

mod agent;
mod attempt;
mod register;
mod users;

pub use register::start;

use derisk::polkit::AuthDialog;
use tokio::sync::mpsc;

/// The object path polkitd calls the agent at.
const OBJECT_PATH: &str = "/org/derisk/PolicyKit1/AuthenticationAgent";

/// What the person did in a request's dialog.
#[derive(Debug)]
pub enum Reply {
    /// Answered PAM's prompt.
    Answer(String),
    /// Chose someone else to authenticate as.
    Identity(usize),
    /// Closed the dialog.
    Cancel,
}

/// A request the [`Session`] shows: the dialog, and where to send what the
/// person does.
///
/// [`Session`]: crate::host::Session
pub struct Prompt {
    /// polkit's cookie for it.
    pub cookie: String,
    /// What the dialog shows.
    pub dialog: AuthDialog,
    /// Back to the request's conversation.
    pub replies: mpsc::UnboundedSender<Reply>,
}
