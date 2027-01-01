//! One app of the store: where it is listed and how well it fits a search.

use std::sync::Arc;

use crate::{
    Offer, Remote, Source,
    appstream::{Component, Release},
    category::{self, Category},
    flatpak::Installed,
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
    /// The remote whose catalogue has it.
    remote: Option<Arc<Remote>>,
    /// The file of its icon.
    icon: Option<String>,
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
            remote: None,
            icon: None,
            haystack,
        }
    }

    /// From the catalogue that `remote` has in `folder`, its icons beside it.
    #[must_use]
    pub fn listed(component: Component, remote: &Arc<Remote>, folder: &str) -> Self {
        let icon = component.icon.as_ref();
        let icon = icon.filter(|(file, _)| !file.contains('/'));
        Self {
            icon: icon.map(|(file, size)| format!("{folder}/icons/{size}x{size}/{file}")),
            remote: Some(remote.clone()),
            ..Self::new(component)
        }
    }

    /// From what an installed app says of itself, which is enough where no
    /// catalogue has it.
    #[must_use]
    pub fn installed(app: &Installed) -> Self {
        let name = Some(&app.name).filter(|name| !name.is_empty());
        let component = Component {
            id: app.id.clone(),
            name: name.unwrap_or(&app.id).clone(),
            summary: app.summary.clone(),
            ..Component::default()
        };
        Self {
            icon: app.icon.clone(),
            ..Self::new(component)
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

    /// The remote whose catalogue has it, for an app that flatpak installs.
    #[must_use]
    pub const fn remote(&self) -> Option<&Arc<Remote>> {
        self.remote.as_ref()
    }

    /// The name its icon is asked for by: its file, or the app's ID for one
    /// whose store is asked.
    #[must_use]
    pub fn picture(&self) -> Option<&str> {
        let asked = || self.offer()?.icon.then_some(self.id());
        self.icon.as_deref().or_else(asked)
    }

    /// Its newest release, the one AppStream lists first.
    #[must_use]
    pub fn latest(&self) -> Option<&Release> {
        self.component.releases.first()
    }

    /// Its newest release that is for everyone, which What's new shows.
    #[must_use]
    pub fn newest(&self) -> Option<&Release> {
        let mut releases = self.component.releases.iter();
        releases.find(|release| !release.development)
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

impl From<Component> for App {
    fn from(component: Component) -> Self {
        Self::new(component)
    }
}
