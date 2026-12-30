//! One app of another system.

use crate::{App, Source};

/// One app, from each store that has it.
#[derive(Clone, Debug)]
pub struct Entry {
    /// The app as each store has it, in the order of [`Source::ALL`]. There
    /// is always one.
    offers: Vec<App>,
}

impl Entry {
    pub(super) fn of(app: App) -> Self {
        Self { offers: vec![app] }
    }

    /// The app as its first store has it.
    #[must_use]
    pub fn first(&self) -> &App {
        &self.offers[0]
    }

    /// The app as each store has it.
    #[must_use]
    pub fn offers(&self) -> &[App] {
        &self.offers
    }

    /// The names of the stores that have it.
    #[must_use]
    pub fn stores(&self) -> String {
        let names = self.offers.iter().filter_map(App::source);
        names.map(Source::name).collect::<Vec<_>>().join(", ")
    }

    /// Puts `app` where its store goes, in place of what that store had.
    pub(super) fn put(&mut self, app: App) {
        match self.offers.binary_search_by_key(&app.source(), App::source) {
            Ok(at) => self.offers[at] = app,
            Err(at) => self.offers.insert(at, app),
        }
    }
}
