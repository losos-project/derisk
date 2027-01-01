//! Submenus: rows that belong together are listed as one, which opens them.
//!
//! The apps of another system (Windows, Android) and those of a virtual
//! machine are a group, and so are an app's desktop actions, the apps that
//! come with the desktop, what the desktop and the focused window do, and the
//! notifications, of which the first few are listed beside their group.

mod fold;
mod owner;

use derisk_words::t;
use std::collections::HashMap;

use super::{
    entry::Entry,
    history::History,
    score::{has, score},
};
use owner::Member;
pub use owner::{Owner, Part};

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
        let (title, detail) = if self.of == Owner::Desktop(Part::Notifications) {
            let detail = t!("%{count} notifications", count = rest);
            (t!("All notifications").to_owned(), detail)
        } else {
            (self.name.clone(), format!("{count} {what}"))
        };
        let mut row = Entry::new(first.category, &first.icon, title, Vec::new()).detail(detail);
        row.group = Some(self);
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
    /// Every entry of `group` that matches `query`, best first.
    pub(crate) fn inside(
        &self,
        group: &Group,
        entries: &[Entry],
        query: &str,
        history: &History,
    ) -> Vec<usize> {
        let wanted = Member::of(group);
        let members = entries.iter().enumerate();
        let members = members.filter(|(_, entry)| self.member(entry) == Some(wanted));
        let mut hits: Vec<_> = members
            .filter_map(|(at, entry)| {
                let score = score(entry, query.trim())?;
                Some((score + history.boost(entry), at))
            })
            .collect();
        hits.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        let hits: Vec<_> = hits.into_iter().map(|(_, at)| at).collect();
        Self::sharpen(entries, &hits, query)
    }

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
