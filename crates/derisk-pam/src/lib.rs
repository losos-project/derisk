//! A safe client of Linux-PAM.
//!
//! [`Transaction`] is one login: it starts for a service and a user,
//! authenticates, checks the account and opens a session. PAM's modules ask
//! the person their questions through a [`Conversation`], which the caller
//! writes. What a refusal or an expired password means is the caller's to
//! decide; this crate only makes the calls.

#![deny(missing_docs, unsafe_op_in_unsafe_fn)]

mod conversation;
mod converse;
mod error;
mod ffi;
mod transaction;

pub use conversation::{Conversation, Style};
pub use error::{Error, Status};
pub use transaction::Transaction;
pub use zeroize::Zeroizing;

#[cfg(test)]
mod tests;
