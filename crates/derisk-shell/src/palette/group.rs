//! Accordions: rows that belong together are listed as one, which opens them
//! under it.
//!
//! The apps of another system (Windows, Android) and those of a virtual
//! machine are a group, and so are an app's desktop actions, the apps that
//! come with the desktop, and what the desktop and the focused window do.

mod fold;
mod owner;
mod running;

use std::collections::HashMap;

use super::{entry::Entry, score::has};
use owner::Member;
pub use owner::{Owner, Part};

/// How a row stands to those around it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Place {
    /// On its own.
    #[default]
    Alone,
    /// It has a group's rows, which are not listed.
    Folded,
    /// It has a group's rows, which follow it.
    Open,
    /// It is one of the rows of the group above it.
    Within,
}

/// Rows listed as one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    /// Whose they are.
    pub of: Owner,
    /// Its name.
    pub name: String,
}

impl Group {
    /// Tells its row from the others.
    #[must_use]
    pub fn key(&self) -> String {
        self.of.key()
    }

    /// Its row in place of `first`, the best of those it has: `apps` apps
    /// and `rest` other rows.
    fn row(self, first: &Entry, apps: usize, rest: usize) -> Entry {
        let (count, what) = match (apps, rest) {
            (0, 1) => (1, "action"),
            (0, rest) => (rest, "actions"),
            (1, _) => (1, "app"),
            (apps, _) => (apps, "apps"),
        };
        let mut row = Entry::new(first.category, &first.icon, self.name.clone(), Vec::new())
            .detail(format!("{count} {what}"));
        row.group = Some(self);
        row.place = Place::Folded;
        row
    }
}

/// The apps that are listed in a group, by ID, and the group each is in.
/// [`Groups::set_machines`] adds those of virtual machines.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Groups(HashMap<String, Group>);

impl FromIterator<(String, Group)> for Groups {
    fn from_iter<T: IntoIterator<Item = (String, Group)>>(apps: T) -> Self {
        Self(apps.into_iter().collect())
    }
}

impl Groups {
    /// The `hits` that have `query` as it was typed, or all when none has.
    /// The IDs of a system's apps begin alike, so letters scattered over
    /// one match them all.
    fn sharpen(entries: &[Entry], hits: &[usize], query: &str) -> Vec<usize> {
        let has = hits
            .iter()
            .copied()
            .filter(|&hit| has(&entries[hit], query));
        let has: Vec<_> = has.collect();
        if has.is_empty() { hits.to_vec() } else { has }
    }
}
