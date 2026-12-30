//! PAM's questions, relayed to whoever draws the screen.

use std::io::{Read, Write};

use derisk_login::greetd::{self, AuthMessageType, Request, Response};
use derisk_pam::{Style, Zeroizing};

/// Where the conversation's messages go and its answers come from: the
/// greeter's socket, or the lock screen's pipe.
pub(crate) trait Channel: Read + Write {}

impl<T: Read + Write> Channel for T {}

/// PAM's conversation, relayed as greetd's protocol: each PAM message
/// becomes an `auth_message` response, and the next request answers it.
pub(crate) struct Conversation {
    channel: Option<Box<dyn Channel>>,
    /// The other side cancelled mid-conversation; its cancel is still to be
    /// answered.
    pub(super) cancelled: bool,
    /// The other side sent something other than an answer or a cancel.
    pub(super) unexpected: bool,
    /// The channel failed; the other side is gone.
    pub(super) broken: bool,
}

impl Conversation {
    /// A conversation over `channel`, or with nobody.
    pub(crate) fn new(channel: Option<Box<dyn Channel>>) -> Self {
        Self {
            channel,
            cancelled: false,
            unexpected: false,
            broken: false,
        }
    }

    /// Lets go of the channel: whatever PAM asks from now on gets no answer.
    pub(super) fn hang_up(&mut self) {
        self.channel = None;
    }
}

impl derisk_pam::Conversation for Conversation {
    /// Asks one thing. The answer is empty when the other side gave none, and
    /// `None` when it cancelled or is gone.
    fn ask(&mut self, style: Style, text: &str) -> Option<Zeroizing<String>> {
        let channel = self.channel.as_mut()?;
        let message = Response::AuthMessage {
            auth_message_type: match style {
                Style::Secret => AuthMessageType::Secret,
                Style::Visible => AuthMessageType::Visible,
                Style::Error => AuthMessageType::Error,
                Style::Info => AuthMessageType::Info,
            },
            auth_message: text.to_owned(),
        };
        let request =
            greetd::write_response(channel, &message).and_then(|()| greetd::read_request(channel));
        match request {
            Ok(Request::PostAuthMessageResponse { response }) => {
                Some(Zeroizing::new(response.unwrap_or_default()))
            }
            Ok(Request::CancelSession) => {
                self.cancelled = true;
                None
            }
            Ok(_) => {
                self.unexpected = true;
                None
            }
            Err(_) => {
                self.broken = true;
                None
            }
        }
    }
}

#[cfg(test)]
mod tests;
