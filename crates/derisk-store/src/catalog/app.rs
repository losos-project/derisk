//! One app of the store: where it is listed and how well it fits a search.

use crate::{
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

    /// Its newest release, the one AppStream lists first.
    #[must_use]
    pub fn latest(&self) -> Option<&Release> {
        self.component.releases.first()
    }

    /// How well it matches `query` (lower case), higher being better, or
    /// `None` when it does not. Every word of the query must be found.
    #[must_use]
    pub fn score(&self, query: &str) -> Option<u32> {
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
