//! The apps of other systems, from all their stores.

mod entry;

use std::collections::{BTreeMap, HashMap};

pub use entry::Entry;

use crate::{App, Category, Platform, Source, Trial, Trials, appstream::Component};

/// The apps of other systems, by ID and by system.
#[derive(Clone, Debug, Default)]
pub struct Shelves {
    entries: Vec<Entry>,
    /// Where each store's copy of an app is, by its ID.
    by_id: HashMap<String, usize>,
    by_package: HashMap<String, usize>,
    by_platform: BTreeMap<Platform, Vec<usize>>,
    android: Option<Trials>,
}

impl Shelves {
    /// The shelves with `components` on them.
    pub fn new(components: impl IntoIterator<Item = Component>) -> Self {
        let mut shelves = Self::default();
        for component in components {
            shelves.put(component);
        }
        // Lower-case names are made once each: there are tens of thousands.
        let entries = &shelves.entries;
        let mut order: Vec<usize> = (0..entries.len()).collect();
        order.sort_by_cached_key(|&at| Self::by_name(&entries[at]));
        for at in order {
            if let Some(source) = entries[at].first().source() {
                let listed = shelves.by_platform.entry(source.platform());
                listed.or_default().push(at);
            }
        }
        shelves
    }

    /// The same, with what came of testing the Android apps.
    #[must_use]
    pub fn with_trials(self, android: Option<Trials>) -> Self {
        Self { android, ..self }
    }

    /// What is known of whether `app` works here: what its store's apps are
    /// known for, or what came of testing it, where there are results for
    /// its system.
    #[must_use]
    pub fn trial(&self, app: &App) -> Option<Trial> {
        let offer = app.offer()?;
        if !offer.problem.is_empty() {
            return Some(Trial::Problem(offer.problem.clone()));
        }
        let trials = match offer.source.platform() {
            Platform::Android => self.android.as_ref()?,
            _ => return None,
        };
        Some(trials.of(app.id(), &app.component))
    }

    /// Adds `components`, or puts them in place of what the same store said
    /// of the same app before.
    pub fn add(&mut self, components: impl IntoIterator<Item = Component>) {
        for component in components {
            let Some(at) = self.put(component) else {
                continue;
            };
            let entry = &self.entries[at];
            let Some(source) = entry.first().source() else {
                continue;
            };
            let name = Self::by_name(entry);
            let listed = self.by_platform.entry(source.platform()).or_default();
            let after = listed.partition_point(|&at| Self::by_name(&self.entries[at]) <= name);
            listed.insert(after, at);
        }
    }

    fn by_name(entry: &Entry) -> String {
        entry.first().component.name.to_lowercase()
    }

    /// Takes in one store's copy of an app, and says where its entry is
    /// when it is a new one.
    fn put(&mut self, component: Component) -> Option<usize> {
        let package = component.offer.as_deref()?.package.clone();
        let app = App::new(component);
        let same = || {
            self.by_package
                .get(&package)
                .filter(|_| !package.is_empty())
        };
        let known = self.by_id.get(app.id()).or_else(same).copied();
        let at = known.unwrap_or(self.entries.len());
        self.by_id.insert(app.id().to_owned(), at);
        if !package.is_empty() {
            self.by_package.insert(package, at);
        }
        if let Some(entry) = self.entries.get_mut(at) {
            entry.put(app);
            return None;
        }
        self.entries.push(Entry::of(app));
        Some(at)
    }

    /// The app that has `id` in one of its stores.
    #[must_use]
    pub fn entry(&self, id: &str) -> Option<&Entry> {
        self.by_id.get(id).map(|&at| &self.entries[at])
    }

    /// The app `id`, as the store that calls it so has it.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&App> {
        let mut offers = self.entry(id)?.offers().iter();
        offers.find(|app| app.id() == id)
    }

    /// `platform`'s apps, by name; those of one category only when
    /// `category` names one.
    pub fn of(
        &self,
        platform: Platform,
        category: Option<Category>,
    ) -> impl Iterator<Item = &Entry> {
        self.by_platform
            .get(&platform)
            .into_iter()
            .flatten()
            .map(|&at| &self.entries[at])
            .filter(move |entry| {
                category.is_none_or(|category| entry.first().categories.first() == Some(&category))
            })
    }

    /// The categories `platform` has apps in, with how many.
    #[must_use]
    pub fn categories(&self, platform: Platform) -> Vec<(Category, usize)> {
        let mut counts: BTreeMap<Category, usize> = BTreeMap::new();
        for entry in self.of(platform, None) {
            if let Some(&category) = entry.first().categories.first() {
                *counts.entry(category).or_default() += 1;
            }
        }
        let all = Category::ALL.into_iter();
        all.filter_map(|category| Some((category, *counts.get(&category)?)))
            .collect()
    }

    /// The apps that match `query` (lower case), of one system only when
    /// `platform` names one, each with how well.
    pub fn hits(&self, platform: Option<Platform>, query: &str) -> Vec<(u32, &App)> {
        let mut hits = Vec::new();
        for entry in &self.entries {
            let app = entry.first();
            let of = app.source().map(Source::platform);
            if platform.is_some_and(|platform| of != Some(platform)) {
                continue;
            }
            hits.extend(app.score(query).map(|score| (score, app)));
        }
        hits
    }
}
