//! The store's threads: everything that runs flatpak or reads its files.
//!
//! The store is drawn on the compositor's thread, between every other
//! window's frames, so nothing it does there may wait. Reading the
//! catalogue takes a second or two, an install minutes. So the app hands
//! orders to these threads and reads their events each frame: one thread
//! carries out the orders, one at a time, another loads icons, so a long
//! install never holds up the pictures of the page being scrolled, a third
//! asks for ratings and reviews, which come from the network and not from
//! flatpak, and a check for updates has a thread of its own. Other systems'
//! stores have threads of their own too, as each takes its time to answer.

#[cfg(target_arch = "wasm32")]
mod stub;
#[cfg(not(target_arch = "wasm32"))]
mod threads;

use std::{collections::HashSet, path::PathBuf, sync::Arc};

use derisk_profiles::{Lead, Profile};
use image::RgbaImage;

use crate::{
    Facts, Next, Package, Remote, Shelves, Source, Themed, appstream::Component, catalog::Catalog,
    flatpak::Installed, reviews::Reviews, stores::Tor,
};

#[cfg(target_arch = "wasm32")]
pub(crate) use stub::Worker;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use threads::Worker;

/// What the app asks for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Order {
    /// Fetch the remotes' catalogues anew, then load.
    Refresh,
    /// Install an app: the remote that has it, its whole ref there, and its
    /// name to tell the person.
    Install {
        remote: Arc<Remote>,
        whole: String,
        name: String,
    },
    /// Remove an installed app from its installation.
    Remove {
        id: String,
        name: String,
        installation: String,
    },
    /// Update one app (its ID and name), or with `None` every app with an
    /// update.
    Update(Option<(String, String)>),
    /// Open an installed app, by its ID.
    Open(String),
    /// Install the app a `.flatpakref` names, or add the remote a
    /// `.flatpakrepo` describes: a file opened in the store.
    File(PathBuf),
    /// Install the Flatpak in a package file.
    Package(PathBuf, Package),
    /// Install an app from another system's store: its ID there, and its
    /// name.
    Get {
        source: Source,
        id: String,
        name: String,
    },
    /// Open an app's page in the store its system has.
    Page(Source, String),
    /// Open an app of the virtual Android phone, by its package.
    Phone(String),
    /// Open Compatibility's page of a system, by its name, to set it up.
    SetUp(&'static str),
    /// Reach the other systems' stores through Tor, or directly.
    Tor(bool),
}

#[cfg(not(target_arch = "wasm32"))]
impl Order {
    /// Whether it can change which Flatpaks are installed.
    pub(crate) fn changes_flatpaks(&self) -> bool {
        !matches!(
            self,
            Self::Open(_)
                | Self::Get { .. }
                | Self::Page(..)
                | Self::Phone(_)
                | Self::SetUp(_)
                | Self::Tor(_)
        )
    }
}

/// What the app asks another system's store.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Question {
    Search(Source, String),
    /// All it says of an app.
    About(Source, String),
    /// What a package file is, which is asked of no store.
    Package(PathBuf),
    /// Hand a package file to the other system it is for.
    HandOver(PathBuf, Package),
}

/// What an app's page wants beyond the catalogue.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Wanted {
    /// An app's ratings and reviews, by its ID.
    Reviews(String),
    /// What a remote says of an app, by its whole ref.
    Facts(Arc<Remote>, String),
    /// A screenshot, by its address, which comes as an icon does: a
    /// remote's, or one of another system's store.
    Screenshot(Option<Source>, String),
    /// Who makes the app with this ID, and what leads to them.
    Developer(String, Box<Lead>),
    /// A picture of theirs, by its address, which comes as an icon does.
    Picture(String),
}

/// What is known of other systems' apps.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub(crate) enum Told {
    /// The apps in the lists.
    Shelves(Box<Shelves>),
    Tor(Option<Tor>),
    /// The packages the virtual Android phone has.
    Phone(HashSet<String>),
    /// What a store found, or why it did not search.
    Found {
        source: Source,
        words: String,
        found: Result<Vec<Component>, String>,
    },
    /// All that a store says of an app.
    More(Vec<Component>),
    /// What a package file is, or why nothing here opens it.
    Package(PathBuf, Result<Package, String>),
    /// What came of handing a package file over.
    HandedOver(PathBuf, Result<String, String>),
}

/// What the threads tell the app. A browser's build has no threads, and
/// never makes one.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub(crate) enum Event {
    /// What the order thread is doing, while it does, and whether that can
    /// be cancelled.
    Doing { what: String, stoppable: bool },
    /// The icon theme's pictures of apps, listed.
    Themed(Arc<Themed>),
    /// The catalogue, read.
    Catalog(Result<Arc<Catalog>, String>),
    /// The installed apps, or why flatpak could not list them.
    Installed(Result<Vec<Installed>, String>),
    /// The apps with an update waiting, or why no remote could be asked,
    /// from the `asked`th check: an earlier one may answer later.
    Updates {
        asked: u64,
        updates: Result<Vec<String>, String>,
    },
    /// An app was updated, or with `None` every app.
    Updated(Option<String>),
    /// A line flatpak printed, and how far along it says it is.
    Line { line: String, progress: Option<f32> },
    /// An order finished: what to tell the person, or what went wrong.
    Done(Result<String, String>),
    /// App `id` did not open after all, and why.
    Unopened { id: String, error: String },
    /// The first load finished, and the thread waits for orders.
    Idle,
    /// An icon, decoded, or `None` when it could not be.
    Icon {
        file: String,
        image: Option<RgbaImage>,
    },
    /// An app's ratings and reviews, or why they could not be had.
    Reviews {
        id: String,
        reviews: Result<Reviews, String>,
    },
    /// Who makes the app with this ID, or why it could not be found out.
    Developer {
        id: String,
        found: Result<Option<Profile>, String>,
    },
    /// What flatpak knows of the app of this whole ref, if it answered.
    Facts { whole: String, facts: Option<Facts> },
    /// What the person can do about the order that is about to fail.
    Next(Next),
    /// What is known of other systems' apps.
    Stores(Told),
}
