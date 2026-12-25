//! Accounts on this machine: how a person signs in, and who may.
//!
//! - [`signin`]: password, fingerprint, security key and verification codes.
//! - [`users`]: the people with an account, and adding and removing them.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod signin;
mod totp;
pub mod users;
