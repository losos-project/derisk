//! The apps of Android, Windows, macOS, Apple's other systems, Ubuntu and
//! Fedora: systems of a person's own that run here. The apps of those that
//! have windows each open as one of their own on the desktop. Each app shows
//! its system's state with Start and Stop beside it, its setup's progress the
//! first time, and every app it has, as icons that open them.
//!
//! The systems themselves are the OS's: LosOS's `android-app-support`,
//! `windows-app-support` and the others like them (losos-desktop,
//! `nixos/pkgs/`) download them, run them and open their apps. This crate
//! only asks them:
//!
//! - [`Guest`] is which of them, and what it is called.
//! - [`Status`] is its answer to `status`, a line of JSON
//!   ([`Status::parse`]).
//! - [`GuestApp`] is one of its apps, from the list it keeps.
//! - [`GuestModel`] is everything an app knows and does, which
//!   `derisk-gpui` draws.

#![deny(missing_docs)]

mod act;
#[cfg(not(target_arch = "wasm32"))]
mod app_list;
mod apps;
mod guest;
mod listing;
pub mod model;
mod page;
mod status;
mod words;
#[cfg(not(target_arch = "wasm32"))]
mod worker;

pub use act::Act;
pub use apps::GuestApp;
pub use guest::Guest;
pub use model::{GuestModel, Page};
pub use status::{Runs, State, Status};
