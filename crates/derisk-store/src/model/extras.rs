//! What an app's page shows beyond the catalogue, asked for as it opens.

use super::{Said, StoreModel};
use crate::{App, Developer, Facts, worker::Wanted};

impl StoreModel {
    /// Asks for app `id`'s ratings and reviews the first time, and again
    /// once a failure was forgotten; they are in `said` when they arrive.
    pub fn ask_reviews(&mut self, id: &str) {
        if !self.said.contains_key(id) && self.worker.want(Wanted::Reviews(id.to_owned())) {
            self.said.insert(id.to_owned(), Said::Asked);
        }
    }

    /// Asks what flatpak knows of `app` the first time; it is in `facts`
    /// when it arrives.
    pub fn ask_facts(&mut self, app: &App) {
        let whole = app.component.bundle.as_deref();
        let Some((remote, whole)) = app.remote().zip(whole) else {
            return;
        };
        let wanted = || Wanted::Facts(remote.clone(), whole.to_owned());
        if !self.facts.contains_key(whole) && self.worker.want(wanted()) {
            self.facts.insert(whole.to_owned(), None);
            self.wanted.insert(whole.to_owned());
        }
    }

    /// What flatpak knows of `app`, once it answered.
    #[must_use]
    pub fn facts_of(&self, app: &App) -> Option<&Facts> {
        self.facts.get(app.component.bundle.as_deref()?)?.as_ref()
    }

    /// Asks for `app`'s screenshot at `address` the first time since a page
    /// was opened; it comes with the icons.
    pub fn ask_screenshot(&mut self, app: &App, address: &str) {
        let wanted = || Wanted::Screenshot(app.source(), address.to_owned());
        if !self.icons_asked.contains(address) && self.worker.want(wanted()) {
            self.icons_asked.insert(address.to_owned());
            self.wanted.insert(address.to_owned());
        }
    }

    /// Whether `file`, a picture's, is a screenshot's address.
    #[must_use]
    pub fn is_screenshot(file: &str) -> bool {
        file.starts_with("https://")
    }

    /// Forgets what could not be had, so that a page opened again, or a
    /// refresh, asks for it once more, and the screenshots, which are too
    /// large to keep for every page.
    pub(super) fn forget_failed(&mut self) {
        self.said.retain(|_, said| !matches!(said, Said::Failed(_)));
        self.developers
            .retain(|_, developer| !matches!(developer, Developer::Failed(_)));
        let wanted = &self.wanted;
        self.facts
            .retain(|whole, facts| facts.is_some() || wanted.contains(whole));
        self.icons_asked
            .retain(|file| !Self::is_screenshot(file) || wanted.contains(file));
    }
}
