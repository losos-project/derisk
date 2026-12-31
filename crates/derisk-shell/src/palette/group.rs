//! Submenus: rows that belong together are listed as one, which opens them.
//!
//! The apps of another system (Windows, Android) are a group, and so are an
//! app's desktop actions. Without them each system's apps and every page of
//! Settings would fill the list.

mod fold;

use std::collections::HashMap;

use derisk_plugin::palette::Category;

use super::{
    entry::Entry,
    history::History,
    score::{has, score},
};
use derisk_actions::action::Action;

/// Rows listed as one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    /// Whose they are.
    pub of: Owner,
    /// Its name.
    pub name: String,
}

/// Whose rows a group has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Owner {
    /// The app with this ID, whose actions they are.
    App(String),
    /// Another system, whose apps they are.
    System {
        /// Tells it from the others.
        key: String,
        /// The icon theme's name for its picture.
        icon: String,
    },
}

impl Group {
    /// Tells its row from the others.
    #[must_use]
    pub fn key(&self) -> String {
        match &self.of {
            Owner::App(id) => format!("group:app:{id}"),
            Owner::System { key, .. } => format!("group:system:{key}"),
        }
    }

    /// Its row in place of `first`, the best of the `count` it has.
    fn row(self, first: &Entry, count: usize) -> Entry {
        let what = match self.of {
            Owner::App(_) => "actions",
            Owner::System { .. } => "apps",
        };
        let mut row = Entry::new(first.category, &first.icon, self.name.clone(), Vec::new())
            .detail(format!("{count} {what}"));
        row.group = Some(self);
        row
    }
}

/// Which group an entry is in, without a copy of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Member<'a> {
    Action(&'a str),
    System(&'a Group),
}

/// The other systems' apps, by ID, with the group each is in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Groups(HashMap<String, Group>);

impl FromIterator<(String, Group)> for Groups {
    fn from_iter<T: IntoIterator<Item = (String, Group)>>(apps: T) -> Self {
        Self(apps.into_iter().collect())
    }
}

impl Groups {
    fn member<'a>(&'a self, entry: &'a Entry) -> Option<Member<'a>> {
        match (entry.category, entry.actions.first()?) {
            (Category::App, Action::Launch { app }) => self.0.get(app).map(Member::System),
            (Category::AppAction, Action::LaunchAction { app, .. }) => Some(Member::Action(app)),
            _ => None,
        }
    }

    /// Every entry of `group` that matches `query`, best first.
    pub(crate) fn inside(
        &self,
        group: &Group,
        entries: &[Entry],
        query: &str,
        history: &History,
    ) -> Vec<usize> {
        let wanted = match &group.of {
            Owner::App(id) => Member::Action(id),
            Owner::System { .. } => Member::System(group),
        };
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
