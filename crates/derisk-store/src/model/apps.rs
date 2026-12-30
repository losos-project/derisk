//! Looking an app up, wherever it is from.

use std::sync::Arc;

use super::StoreModel;
use crate::{App, Catalog, Shelves, Trial};

/// Every app the store knows, Flathub's and other systems'.
#[derive(Clone, Debug)]
pub struct Apps {
    catalog: Option<Arc<Catalog>>,
    shelves: Option<Arc<Shelves>>,
}

impl Apps {
    /// The app with ID `id`.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&App> {
        let flathub = self.catalog.as_ref().and_then(|catalog| catalog.get(id));
        flathub.or_else(|| self.shelves.as_ref()?.get(id))
    }

    /// What is known of whether `app` works on this computer.
    #[must_use]
    pub fn trial(&self, app: &App) -> Option<Trial> {
        match app.offer() {
            Some(_) => self.shelves.as_ref()?.trial(app),
            None => self.catalog.as_ref()?.trial(app),
        }
    }
}

impl StoreModel {
    /// Every app the store knows.
    #[must_use]
    pub fn apps(&self) -> Apps {
        Apps {
            catalog: self.catalog.clone(),
            shelves: self.stores.shelves.clone(),
        }
    }
}
