//! First-boot setup without a toolkit: the pages `derisk setup` asks, their
//! rules, the commands that save the answers, and the checks around them.
//!
//! A freshly installed system has no users (LosOS has no account in its
//! image; a user is a systemd-homed home area), so the first boot asks for a
//! language, a keyboard layout, a time zone, a network and the first account,
//! and then hands the screen to the login screen.
//!
//! - [`apply`]: running the commands, and whether there is anything to set up.
//! - [`first_login`]: the ticket that logs the account just made straight in.
//! - [`password_age`]: how often the system wants passwords changed.
//! - [`pwquality`]: homed's password quality check, while the password is typed.

#![deny(missing_docs)]

pub mod apply;
mod applying;
mod choices;
pub mod first_login;
mod flow;
mod layout;
mod nav;
pub mod password_age;
mod plan;
pub mod pwquality;
mod step;
#[cfg(test)]
mod tests;

pub use applying::Applying;
pub use choices::{Account, Choices};
pub use flow::Setup;
pub use layout::{Layout, Usual};
pub use nav::{Buttons, Nav, Outcome};
pub use plan::{Task, plan};
pub use step::Step;
