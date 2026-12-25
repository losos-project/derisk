//! The store's threads: everything that runs flatpak or reads its files.
//!
//! The store is drawn on the compositor's thread, between every other
//! window's frames, so nothing it does there may wait. Reading Flathub's
//! catalogue takes a second or two, an install minutes. So the app hands
//! orders to these threads and reads their events each frame: one thread
//! carries out the orders, one at a time, another loads icons, so a long
//! install never holds up the pictures of the page being scrolled, a third
//! asks for ratings and reviews, which come from the network and not from
//! flatpak, and a check for updates has a thread of its own.

#[cfg(target_arch = "wasm32")]
mod stub;
#[cfg(not(target_arch = "wasm32"))]
mod threads;

use std::sync::Arc;

use image::RgbaImage;

use crate::{catalog::Catalog, flatpak::Installed, reviews::Reviews};

#[cfg(target_arch = "wasm32")]
pub(crate) use stub::Worker;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use threads::Worker;

/// What the app asks for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Order {
    /// Fetch Flathub's catalogue anew, then load.
    Refresh,
    /// Install an app from Flathub: its ID, its whole ref when the
    /// catalogue has it, and its name to tell the person.
    Install {
        id: String,
        whole: Option<String>,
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
    File(std::path::PathBuf),
}

/// What the threads tell the app. A browser's build has no threads, and
/// never makes one.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub(crate) enum Event {
    /// What the order thread is doing, while it does, and whether that can
    /// be cancelled.
    Doing { what: String, stoppable: bool },
    /// The catalogue, read.
    Catalog(Result<Arc<Catalog>, String>),
    /// The installed apps, or why flatpak could not list them.
    Installed(Result<Vec<Installed>, String>),
    /// The apps with an update waiting, or why Flathub could not be asked,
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
}
