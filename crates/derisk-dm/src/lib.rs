//! What runs on the bare seat, before and between sessions, and PAM, which
//! only this crate talks to.
//!
//! - [`dm`]: `derisk display-manager`, which logs people in.
//! - [`greeter`]: the login screen it shows, and the empty compositor the
//!   screens here are drawn on.
//! - [`installer`] and [`firstboot`]: the installer and first-boot setup.
//! - [`auth`]: `derisk auth`, the lock screen's PAM process.
//! - [`pam`]: the conversations with PAM behind both.

#![deny(missing_docs)]

pub mod auth;
pub mod dm;
pub mod firstboot;
pub mod greeter;
pub mod installer;
pub mod pam;
