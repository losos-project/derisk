//! Which picture an app is shown with: the icon theme's, else its own.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use super::StoreModel;
use crate::{App, Known, Themed};

/// The icon theme's pictures, and those chosen so far.
#[derive(Default)]
pub(crate) struct Pictures {
    themed: Option<Arc<Themed>>,
    known: Option<Known>,
    /// Icons that their stores turned out not to have.
    missing: HashSet<String>,
    /// By an app's ID: `None` for one that has no picture.
    chosen: HashMap<String, Option<(String, u32)>>,
}

impl Pictures {
    pub(super) fn take(&mut self, themed: Arc<Themed>) {
        self.themed = Some(themed);
    }

    /// Chooses anew for the app whose store has no icon after all: another
    /// store's icons go by their app's ID.
    pub(super) fn miss(&mut self, file: &str) {
        self.chosen.remove(file);
        self.missing.insert(file.to_owned());
    }

    /// Chooses anew: there is another catalogue.
    pub(super) fn forget(&mut self) {
        self.known = None;
        self.chosen.clear();
    }
}

impl StoreModel {
    /// The name `app`'s picture is asked for by, and the size it was kept
    /// at. `None` when it has none, or until it is known which it is.
    pub fn picture(&mut self, app: &App) -> Option<(String, u32)> {
        let themed = self.pictures.themed.clone()?;
        if self.catalog.is_none() && self.catalog_error.is_none() {
            return None;
        }
        if !self.pictures.chosen.contains_key(app.id()) {
            let (catalog, shelves) = (self.catalog.as_deref(), self.stores.shelves.as_deref());
            let known = self
                .pictures
                .known
                .get_or_insert_with(|| Known::new(catalog, shelves));
            // Homebrew's list has no icons, and winget's not many.
            let missing = &self.pictures.missing;
            let own = || app.picture().filter(|(file, _)| !missing.contains(*file));
            let picture = themed
                .picture(app, known)
                .map(|picture| (picture, 0))
                .or_else(|| own().map(|(file, size)| (file.to_owned(), size)))
                .or_else(|| known.icon(app));
            self.pictures.chosen.insert(app.id().to_owned(), picture);
        }
        self.pictures.chosen.get(app.id())?.clone()
    }
}
