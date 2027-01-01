//! The developers of apps, looked for when their names are clicked.

use super::StoreModel;
use crate::{App, Developer, worker::Wanted};

impl StoreModel {
    /// Whether there is somewhere to look for who makes `app`, and nobody
    /// has looked there in vain.
    #[must_use]
    pub fn leads_to_developer(&self, app: &App) -> bool {
        let known = self.developers.get(app.id());
        !cfg!(target_arch = "wasm32")
            && !matches!(known, Some(Developer::Nobody))
            && !app.lead().starts().is_empty()
    }

    /// Looks for who makes `app` the first time, and again once a failure
    /// was forgotten. This asks the websites of the developer and of no one
    /// else, so it is for a page that the person opened to see them.
    pub fn ask_developer(&mut self, app: &App) {
        let id = app.id();
        let wanted = || Wanted::Developer(id.to_owned(), Box::new(app.lead()));
        if !self.developers.contains_key(id) && self.worker.want(wanted()) {
            self.developers.insert(id.to_owned(), Developer::Asked);
        }
    }

    /// Who makes the app with ID `id`, once asked for.
    #[must_use]
    pub fn developer(&self, id: &str) -> Option<&Developer> {
        self.developers.get(id)
    }

    /// Asks for the picture at `address` that a developer's page shows, the
    /// first time since it was opened; it comes with the icons.
    pub fn ask_picture(&mut self, address: &str) {
        let wanted = || Wanted::Picture(address.to_owned());
        if !self.icons_asked.contains(address) && self.worker.want(wanted()) {
            self.icons_asked.insert(address.to_owned());
            self.wanted.insert(address.to_owned());
        }
    }
}
