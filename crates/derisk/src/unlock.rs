//! The lock screen's PAM conversations, each in a `derisk auth` process
//! ([`crate::auth`]) that the session talks greetd's protocol to.

pub(crate) use derisk_login::conversation::{Conversation, drive, fingerprint_offered};
use tracing::warn;

/// Starts a conversation with this executable's `auth`, logging why one
/// could not start.
pub(crate) fn start(service: &str) -> Option<Conversation> {
    let program = std::env::current_exe().ok()?;
    Conversation::start(&program, service)
        .inspect_err(|e| warn!("cannot start derisk auth for {service}: {e}"))
        .ok()
}
