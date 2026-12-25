//! The installer's pages and what they decide, without drawing any of them.
//!
//! `derisk installer -- <backend...>` shows the pages in [`Step`] order and
//! talks to the backend ([`Backend`]) in the JSON-lines protocol of
//! [`derisk_install::install`]. An [`Installer`] holds everything the pages
//! show; a view reads [`Installer::heading`] for the title and the
//! buttons, draws the page body from the fields, and calls
//! [`Installer::press`] for what the buttons did.
//!
//! With a PIN, the backend encrypts the installed system's data so that the
//! computer's TPM unlocks it only once the PIN is typed, and hands back a
//! recovery key. Restart waits until the person has said they kept it: it
//! is the only way in without the PIN, and nothing else has a copy.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod backend;
mod disks;
mod heading;
mod installer;
mod nav;
mod pin;
mod progress;
mod step;
#[cfg(test)]
mod tests;

pub use backend::Backend;
pub use disks::DiskChoice;
pub use heading::{Heading, Next};
pub use installer::Installer;
pub use nav::Nav;
pub use pin::{MIN_PIN, PinChoice};
pub use progress::{LOG_LINES, Progress, RecoveryKey};
pub use step::Step;
