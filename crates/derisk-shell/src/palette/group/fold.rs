//! Listing each group as one row.

use derisk_actions::action::Action;
use derisk_plugin::palette::Category;

use super::{Group, Groups, Member, Owner, Place};
use crate::palette::{
    entry::Entry,
    history::History,
    query::{Scope, scope},
};

impl Groups {
    /// Lists the `hits` of a group as one row, where its best one was.
    ///
    /// An entry stays in the list when it is called what was typed, when no
    /// other of its group begins with that, or when it was picked before. So
    /// do all when they are few, and what the desktop does after a `>`.
    pub(crate) fn fold(
        &self,
        entries: &[Entry],
        hits: &[usize],
        query: &str,
        history: &History,
    ) -> Folded {
        let (scope, query) = scope(query);
        let query = query.to_lowercase();
        let mut gone = vec![false; entries.len()];
        let mut found: Vec<(Member, Vec<usize>)> = Vec::new();
        for &hit in hits {
            let entry = &entries[hit];
            let Some(member) = self.member(entry) else {
                continue;
            };
            if self.is_elsewhere(entry, &query) {
                gone[hit] = true;
                continue;
            }
            if scope == Scope::Commands && matches!(member, Member::Desktop(_)) {
                continue;
            }
            match found.iter_mut().find(|(known, _)| *known == member) {
                Some((_, theirs)) => theirs.push(hit),
                None => found.push((member, vec![hit])),
            }
        }
        let mut rows = Vec::new();
        for (member, theirs) in found {
            let matching = Self::sharpen(entries, &theirs, &query);
            for hit in theirs.iter().filter(|hit| !matching.contains(hit)) {
                gone[*hit] = true;
            }
            let meant = Self::meant(entries, &matching, &query);
            let folded = matching
                .iter()
                .copied()
                .filter(|&hit| meant != Some(hit) && history.boost(&entries[hit]) == 0)
                .skip(member.beside());
            let folded: Vec<_> = folded.collect();
            if folded.is_empty() || member.lists(folded.len()) {
                continue;
            }
            let is_app = |hit: &usize| entries[*hit].category == Category::App;
            let first = folded.iter().copied().find(is_app).unwrap_or(folded[0]);
            for &hit in &folded {
                gone[hit] = hit != first;
            }
            let best = &entries[first];
            let group = match member {
                Member::App(group) => group.clone(),
                Member::Desktop(part) => part.group(),
                Member::Action(app) => Group {
                    of: Owner::App(app.to_owned()),
                    name: self
                        .of_menus(best)
                        .map_or(&best.detail, |group| &group.name)
                        .clone(),
                },
            };
            // A machine's other rows, such as the one that starts it, are not
            // apps.
            let apps = folded.iter().filter(|hit| is_app(hit)).count();
            let count = if apps == 0 { folded.len() } else { apps };
            rows.push(Accordion {
                row: group.row(best, count),
                at: first,
                within: folded,
            });
        }
        Folded {
            hits: hits.iter().copied().filter(|&hit| !gone[hit]).collect(),
            rows,
        }
    }

    /// Whether `entry` is an item of an app's menus that is not to be listed
    /// for `query`. The focused window's are in the catalog twice, and those
    /// that go to the window first are for the row of its app's actions: for
    /// a `query` with the app's name, as every app has a Window menu and many
    /// a Save.
    fn is_elsewhere(&self, entry: &Entry, query: &str) -> bool {
        let group = self.of_menus(entry);
        let Some(group) = group.filter(|_| entry.category == Category::AppCommand) else {
            return false;
        };
        let in_apps_row = matches!(entry.actions.first(), Some(Action::Focus { .. }));
        let app = group.name.to_lowercase();
        let mut words = query.split_whitespace();
        let named = words.any(|word| app.split_whitespace().any(|name| name.starts_with(word)));
        named != in_apps_row
    }

    /// The one of `hits` that `query` is the name of, or the beginning of
    /// the name when it is that of no other.
    fn meant(entries: &[Entry], hits: &[usize], query: &str) -> Option<usize> {
        let titled = |hit: &usize| entries[*hit].title.to_lowercase();
        let named = hits.iter().copied().find(|hit| titled(hit) == query);
        named.or_else(|| {
            let mut begin = hits
                .iter()
                .copied()
                .filter(|hit| titled(hit).starts_with(query));
            begin.next().filter(|_| begin.next().is_none())
        })
    }
}

/// A group's row and those it opens.
struct Accordion {
    row: Entry,
    /// The entry whose place it takes.
    at: usize,
    within: Vec<usize>,
}

impl Accordion {
    /// Its row, and under it the rows it has if it is `open`.
    fn listed(&self, entries: &[Entry], open: &[String]) -> Vec<Entry> {
        let row = self.row.clone();
        if !open.contains(&row.key()) {
            return vec![row];
        }
        let within = self.within.iter();
        let within = within.map(|hit| entries[*hit].clone().placed(Place::Within));
        std::iter::once(row.placed(Place::Open))
            .chain(within)
            .collect()
    }
}

/// What is listed once every group is one row.
pub(crate) struct Folded {
    /// The entries, and the best one of each group in its place.
    pub(crate) hits: Vec<usize>,
    rows: Vec<Accordion>,
}

impl Folded {
    /// `listed`, some of `entries` and rows of no catalog, with the groups'
    /// rows in their places. Those of the groups whose keys are in `open`
    /// follow their group's row.
    pub(crate) fn show(
        &self,
        entries: &[Entry],
        listed: Vec<&Entry>,
        open: &[String],
    ) -> Vec<Entry> {
        let accordion = |entry: &Entry| {
            let mut rows = self.rows.iter();
            rows.find(|group| std::ptr::eq(&raw const entries[group.at], entry))
        };
        let shown = listed.into_iter().flat_map(|entry| {
            accordion(entry)
                .map_or_else(|| vec![entry.clone()], |group| group.listed(entries, open))
        });
        shown.collect()
    }
}
