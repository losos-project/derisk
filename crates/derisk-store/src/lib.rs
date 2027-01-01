//! The Store: the apps of flatpak's remotes, sorted into categories from
//! what their AppStream data says of them, with the release notes they ship
//! on the front page, installed, updated, opened and removed through flatpak.
//!
//! flatpak runs on the computer itself ([`flatpak`]), and says which remotes
//! there are and where their files are ([`Remote`]). The apps of other
//! systems come from their own stores, through LosOS's `losos-catalogues`
//! ([`stores`]), and run in those systems' machines.

#![deny(missing_docs)]

pub mod appstream;
pub mod catalog;
pub mod category;
mod developer;
mod facts;
pub mod flatpak;
mod link;
pub mod model;
mod offer;
mod package;
mod platform;
pub mod reviews;
pub mod shelves;
mod source;
pub mod stores;
mod themed;
mod trial;
mod unfetched;
mod when;
mod worker;

pub use catalog::{App, Catalog, News};
pub use category::Category;
pub use derisk_flatpak::Remote;
pub use derisk_profiles::{Account, Post, Profile, Service};
pub use developer::Developer;
pub use facts::{Facts, Permission};
pub use link::Link;
pub use model::{Answer, Apps, Handing, Next, Page, Said, StoreModel};
pub use offer::Offer;
pub use package::Package;
pub use platform::Platform;
pub use shelves::{Entry, Shelves};
pub use source::{Source, Way};
pub use themed::{Known, Themed};
pub use trial::{Trial, Trials};
pub use unfetched::Unfetched;
pub use when::When;

/// The app's ID.
pub const APP_ID: &str = "org.derisk.store";

/// The app of a LosOS box, which LosOS Desktop comes with.
pub(crate) const LOSOS_APP_ID: &str = "us.dasmat.losos.companion";
