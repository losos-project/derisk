//! Searching the catalogue as the person types.

use super::StoreModel;

impl StoreModel {
    /// The IDs matching the search field, searching again only when the
    /// words changed.
    pub fn found(&mut self) -> Vec<String> {
        let query = self.query.trim().to_lowercase();
        if let Some(catalog) = &self.catalog {
            let stale = self
                .results
                .as_ref()
                .is_none_or(|(asked, _)| *asked != query);
            if stale {
                let ids = catalog
                    .search(&query)
                    .into_iter()
                    .map(|app| app.id().to_owned())
                    .collect();
                self.results = Some((query, ids));
            }
        }
        self.results
            .as_ref()
            .map(|(_, ids)| ids.clone())
            .unwrap_or_default()
    }
}
