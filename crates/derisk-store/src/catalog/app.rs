//! One app of the store: where it is listed and how well it fits a search.

use crate::{
    Offer, Source,
    appstream::{Component, Release},
    category::{self, Category},
};

/// An app in the store: its AppStream data and where it is listed.
#[derive(Clone, Debug)]
pub struct App {
    /// Its AppStream data.
    pub component: Component,
    /// The categories it is listed in, the first the one its card names.
    pub categories: Vec<Category>,
    /// Its application ID.
    id: String,
    /// Lower-case name, summary, keywords and ID, for search.
    haystack: String,
}

impl App {
    /// From its AppStream data.
    #[must_use]
    pub fn new(component: Component) -> Self {
        let categories = category::categorise(&component);
        let id = Self::flatpak_id(&component).to_owned();
        let haystack = [
            component.name.as_str(),
            &component.summary,
            &component.keywords.join(" "),
            &component.id,
            &id,
            &component.developer,
        ]
        .join("\n")
        .to_lowercase();
        Self {
            component,
            categories,
            id,
            haystack,
        }
    }

    /// The application ID flatpak knows `component` by: its bundle's. The
    /// AppStream ID is another one for every app that keeps the older form
    /// with `.desktop` at the end, as Kate's `org.kde.kate.desktop` does.
    fn flatpak_id(component: &Component) -> &str {
        component
            .bundle
            .as_deref()
            .and_then(|bundle| bundle.split('/').nth(1))
            .filter(|id| !id.is_empty())
            .unwrap_or(&component.id)
    }

    /// Its application ID, as flatpak takes and lists it.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Where it comes from, for an app of another system.
    #[must_use]
    pub fn offer(&self) -> Option<&Offer> {
        self.component.offer.as_deref()
    }

    /// The store it comes from, for an app of another system.
    #[must_use]
    pub fn source(&self) -> Option<Source> {
        self.offer().map(|offer| offer.source)
    }

    /// The name its icon is asked for by, and the size it was kept at: a
    /// file of the catalogue's, or the app's ID for one whose store is asked.
    #[must_use]
    pub fn picture(&self) -> Option<(&str, u32)> {
        match &self.component.icon {
            Some((file, size)) => Some((file, *size)),
            None => self.offer()?.icon.then_some((self.id(), 0)),
        }
    }

    /// Its newest release, the one AppStream lists first.
    #[must_use]
    pub fn latest(&self) -> Option<&Release> {
        self.component.releases.first()
    }

    /// How well it matches `query` (lower case), higher being better, or
    /// `None` when it does not. Every word of the query must be found.
    #[must_use]
    pub fn score(&self, query: &str) -> Option<u32> {
        // Most apps don't match, and there are tens of thousands.
        let mut words = query.split_whitespace();
        if !words.all(|word| self.haystack.contains(word)) {
            return None;
        }
        let name = self.component.name.to_lowercase();
        let mut score = 0;
        for word in query.split_whitespace() {
            score += if name == word {
                40
            } else if name.starts_with(word) {
                30
            } else if name.contains(word) {
                20
            } else if self.component.keywords.iter().any(|k| k.contains(word)) {
                10
            } else if self.haystack.contains(word) {
                5
            } else {
                return None;
            };
        }
        // A verified developer breaks a tie between two clones.
        Some(score * 2 + u32::from(self.component.verified))
    }
}
