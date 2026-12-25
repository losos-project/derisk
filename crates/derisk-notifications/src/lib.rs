//! The session's notification server on the session bus
//! ([`notifications`]), apart from the session that draws the cards: it
//! reaches any session that is [`notifications::Notified`].

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod notifications;
