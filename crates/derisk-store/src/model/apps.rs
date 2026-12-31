//! Looking an app up, wherever it is from.

use std::{collections::HashMap, sync::Arc};

use super::StoreModel;
use crate::{App, Catalog, Shelves, Trial};

/// Every app the store knows: the remotes', other systems', and those that
/// are installed.
#[derive(Clone, Debug)]
pub struct Apps {
    catalog: Option<Arc<Catalog>>,
    shelves: Option<Arc<Shelves>>,
    installed: Arc<HashMap<String, App>>,
}

impl Apps {
    /// The app with ID `id`.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&App> {
        let listed = self.catalog.as_ref().and_then(|catalog| catalog.get(id));
        let other = || self.shelves.as_ref()?.get(id);
        listed.or_else(other).or_else(|| self.installed.get(id))
    }

    /// What is known of whether `app` works on this computer.
    #[must_use]
    pub fn trial(&self, app: &App) -> Option<Trial> {
        match app.offer() {
            Some(_) => self.shelves.as_ref()?.trial(app),
            None if app.remote().is_some() => self.catalog.as_ref()?.trial(app),
            None => None,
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
            installed: self.own.clone(),
        }
    }
}
