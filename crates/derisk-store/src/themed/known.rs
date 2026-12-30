//! What tells apps with the same name apart.

use std::collections::HashMap;

use super::maker::Maker;
use crate::{App, Catalog, Platform, Shelves};

/// An icon's file in Flathub's catalogue, and the size it was kept at.
type Icon = Option<(String, u32)>;

/// The names of the apps in the store and who makes those on Flathub.
#[derive(Clone, Debug, Default)]
pub struct Known {
    /// Who makes Flathub's apps with a name, and their icons.
    flathub: HashMap<String, Vec<(Maker, Icon)>>,
    /// How many apps of a system have a name.
    named: HashMap<(Option<Platform>, String), usize>,
}

impl Known {
    /// What these say.
    #[must_use]
    pub fn new(catalog: Option<&Catalog>, shelves: Option<&Shelves>) -> Self {
        let mut known = Self::default();
        for app in catalog.into_iter().flat_map(Catalog::apps) {
            let makers = known.flathub.entry(Self::name(app)).or_default();
            makers.push((Maker::of(app), app.component.icon.clone()));
            known.count(None, app);
        }
        for platform in Platform::ALL {
            let entries = shelves.into_iter().flat_map(|s| s.of(platform, None));
            for entry in entries {
                known.count(Some(platform), entry.first());
            }
        }
        known
    }

    /// `name` without anything but its letters and numbers.
    pub(super) fn flat(name: &str) -> String {
        let letters = name.chars().filter(|c| c.is_alphanumeric());
        letters.flat_map(char::to_lowercase).collect()
    }

    /// What comes before an app's slogan: `Spotify: Music and Podcasts`.
    pub(super) fn short(name: &str) -> &str {
        let short = name.split([':', '–', '—', '|']).next().unwrap_or(name);
        short.split(" - ").next().unwrap_or(short)
    }

    fn name(app: &App) -> String {
        Self::flat(Self::short(&app.component.name))
    }

    fn count(&mut self, platform: Option<Platform>, app: &App) {
        *self.named.entry((platform, Self::name(app))).or_default() += 1;
    }

    /// Whether no other app of its system has its name.
    pub(super) fn is_only(&self, app: &App) -> bool {
        let platform = app.source().map(crate::Source::platform);
        self.named.get(&(platform, Self::name(app))).copied() <= Some(1)
    }

    /// Whether it is by the maker of the app on Flathub with its name. `None`
    /// when Flathub has none.
    pub(super) fn is_flathubs(&self, app: &App) -> Option<bool> {
        let name = Self::name(app);
        let maker = Maker::of(app);
        let makers = self.flathub.get(&name)?;
        Some(makers.iter().any(|(other, _)| other.is(&maker, &name)))
    }

    /// The icon that `app`, of another system, has on Flathub.
    #[must_use]
    pub fn icon(&self, app: &App) -> Option<(String, u32)> {
        let name = Self::name(app);
        let maker = Maker::of(app);
        let mut makers = self.flathub.get(&name)?.iter();
        makers.find(|(other, _)| other.is(&maker, &name))?.1.clone()
    }

    /// Whether the app is called like its maker.
    pub(super) fn is_its_makers(app: &App) -> bool {
        Maker::of(app).is_called(&Self::name(app))
    }
}
