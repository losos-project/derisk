//! The Compatibility app: Android, Windows, macOS, Apple's other systems,
//! Ubuntu and Fedora, systems of a person's own that run here. The apps of
//! those that have windows each open as one of their own on the desktop.
//! Each system has a page with its state, Start and Stop beside it, its
//! setup's progress and every app it has, as icons that open them.
//!
//! The systems themselves are the OS's: LosOS's `android-app-support`,
//! `windows-app-support` and the others like them (losos-desktop,
//! `nixos/pkgs/`) download them, run them and open their apps. This crate
//! only asks them:
//!
//! - [`Guest`] is which of them, and what it is called.
//! - [`Status`] is its answer to `status`, a line of JSON
//!   ([`Status::parse`]).
//! - [`Question`] is what it asks before it sets the system up, which the
//!   page shows with its answers.
//! - [`GuestApp`] is one of its apps, from the list it keeps.
//! - [`GuestModel`] is everything a page knows and does, and [`Systems`]
//!   all of the pages, which `derisk-gpui` draws.

#![deny(missing_docs)]

mod act;
#[cfg(not(target_arch = "wasm32"))]
mod app_list;
mod apps;
mod guest;
mod listing;
pub mod model;
mod page;
mod question;
mod status;
mod systems;
mod words;
#[cfg(not(target_arch = "wasm32"))]
mod worker;

pub use act::Act;
pub use apps::GuestApp;
pub use guest::Guest;
pub use model::GuestModel;
pub use question::{Answer, Question};
pub use status::{Runs, State, Status};
pub use systems::Systems;

/// App ID of Compatibility.
pub const APP_ID: &str = "org.derisk.compatibility";
