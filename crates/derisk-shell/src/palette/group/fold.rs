//! Listing each group as one row.

use super::{Group, Groups, Member, Owner};
use crate::palette::{entry::Entry, history::History};

impl Groups {
    /// Lists the `hits` of a group as one row, where its best one was.
    ///
    /// An entry that is called what was typed, or that was picked before,
    /// stays in the list, and so does one that would be alone in its group.
    pub(crate) fn fold(
        &self,
        entries: &[Entry],
        hits: &[usize],
        query: &str,
        history: &History,
    ) -> Folded {
        let query = query.trim().to_lowercase();
        let stays = |entry: &Entry| entry.title.to_lowercase() == query || history.boost(entry) > 0;
        let mut found: Vec<(Member, Vec<usize>)> = Vec::new();
        for &hit in hits {
            let Some(member) = self.member(&entries[hit]) else {
                continue;
            };
            match found.iter_mut().find(|(known, _)| *known == member) {
                Some((_, theirs)) => theirs.push(hit),
                None => found.push((member, vec![hit])),
            }
        }
        let mut gone = vec![false; entries.len()];
        let mut rows = Vec::new();
        for (member, theirs) in found {
            let matching = Self::sharpen(entries, &theirs, &query);
            for hit in theirs.iter().filter(|hit| !matching.contains(hit)) {
                gone[*hit] = true;
            }
            let mut folded = matching.iter().filter(|hit| !stays(&entries[**hit]));
            let (Some(&first), Some(&second)) = (folded.next(), folded.next()) else {
                continue;
            };
            for &hit in folded.chain([&second]) {
                gone[hit] = true;
            }
            let best = &entries[first];
            let group = match member {
                Member::System(group) => group.clone(),
                Member::Action(app) => Group {
                    of: Owner::App(app.to_owned()),
                    name: best.detail.clone(),
                },
            };
            rows.push((first, group.row(best, matching.len())));
        }
        Folded {
            hits: hits.iter().copied().filter(|&hit| !gone[hit]).collect(),
            rows,
        }
    }
}

/// What is listed once every group is one row.
pub(crate) struct Folded {
    /// The entries, and the best one of each group in its place.
    pub(crate) hits: Vec<usize>,
    /// The groups' rows, by the entry whose place each takes.
    rows: Vec<(usize, Entry)>,
}

impl Folded {
    /// `listed`, some of `entries` and rows of no catalog, with the groups'
    /// rows in their places.
    pub(crate) fn show(&self, entries: &[Entry], listed: Vec<&Entry>) -> Vec<Entry> {
        let row = |entry: &Entry| {
            let mut rows = self.rows.iter();
            rows.find(|(at, _)| std::ptr::eq(&raw const entries[*at], entry))
        };
        let shown = listed
            .into_iter()
            .map(|entry| row(entry).map_or(entry, |(_, row)| row));
        shown.cloned().collect()
    }
}
