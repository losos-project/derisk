//! Searching the catalogues as the person types.

use std::{cmp::Reverse, collections::HashSet};

use super::StoreModel;
use crate::App;

impl StoreModel {
    /// The IDs matching the search field, searching again only when the
    /// words changed or a store answered.
    pub fn found(&mut self) -> Vec<String> {
        let query = self.query.trim().to_lowercase();
        let stale = |(asked, _): &(String, Vec<String>)| *asked != query;
        if self.results.as_ref().is_none_or(stale) {
            let ids = self.search(&query);
            self.results = Some((query, ids));
        }
        let results = self.results.as_ref();
        results.map(|(_, ids)| ids.clone()).unwrap_or_default()
    }

    /// The apps in the catalogues that match `query`, best first and
    /// Flathub's before the others that match as well, then what the stores
    /// that were asked found in their own way.
    fn search(&self, query: &str) -> Vec<String> {
        let platform = self.platform();
        let mut hits: Vec<(u32, &App)> = Vec::new();
        if platform.is_none()
            && let Some(catalog) = &self.catalog
        {
            hits.extend(catalog.hits(query));
        }
        let shelves = self.stores.shelves.as_deref();
        if let Some(shelves) = shelves.filter(|_| !query.is_empty()) {
            hits.extend(shelves.hits(platform, query));
        }
        hits.sort_by_cached_key(|(score, app)| {
            let name = app.component.name.to_lowercase();
            (Reverse(*score), app.offer().is_some(), name)
        });
        let mut ids: Vec<String> = Vec::with_capacity(hits.len());
        ids.extend(hits.into_iter().map(|(_, app)| app.id().to_owned()));
        let Some(shelves) = shelves else {
            return ids;
        };
        let mut known: HashSet<String> = ids.iter().cloned().collect();
        for source in self.askable().filter(|&source| self.asks(source)) {
            let asked = self.stores.asked.get(&source);
            let asked = asked.filter(|asked| asked.words.to_lowercase() == query);
            let Some(Ok(found)) = asked.and_then(|asked| asked.answer.as_ref()) else {
                continue;
            };
            for id in found {
                // An app that several stores have is shown once.
                let id = shelves.entry(id).map(|entry| entry.first().id());
                if let Some(id) = id.filter(|id| !known.contains(*id)) {
                    known.insert(id.to_owned());
                    ids.push(id.to_owned());
                }
            }
        }
        ids
    }
}
