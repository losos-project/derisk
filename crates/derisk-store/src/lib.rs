//! The Store: Flathub's apps, sorted into categories from what their
//! AppStream data says of them, with the release notes they ship on the
//! front page, installed, updated, opened and removed through flatpak.
//!
//! On a PC flatpak runs in the `flatpak` machine, whose apps open on the
//! desktop like any other; on a phone, and on any computer without that
//! machine, it runs on the computer itself ([`flatpak`]).

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod appstream;
pub mod catalog;
pub mod category;
pub mod flatpak;
mod link;
pub mod model;
pub mod reviews;
mod unfetched;
mod when;
mod worker;

pub use catalog::{App, Catalog, News};
pub use category::Category;
pub use link::Link;
pub use model::{Page, Said, StoreModel};
pub use unfetched::Unfetched;
pub use when::When;

/// The app's ID.
pub const APP_ID: &str = "org.derisk.store";
