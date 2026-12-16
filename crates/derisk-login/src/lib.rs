//! Logging in and unlocking, without PAM or a display.
//!
//! - [`greetd`]: the login conversation `derisk greeter` holds with
//!   `derisk display-manager` (or greetd), both halves of it.
//! - [`backlight`]: dimming the screen while a password is typed.
//! - [`lock`]: what the lock screen shows and when it may unlock.
//! - [`polkit`]: the polkit authentication dialog and the helper it relays.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod backlight;
pub mod conversation;
pub mod greetd;
pub mod lock;
mod lock_external;
pub mod polkit;
pub mod session;
pub mod users;
pub mod worker;
