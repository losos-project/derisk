//! What was blacked out, and saying it to the person.

use std::collections::BTreeMap;

use crate::{Kind, Rect};

/// What was blacked out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Report {
    /// The boxes, with what each covers.
    pub boxes: Vec<(Rect, Kind)>,
    /// Why the screen's text could not be read, if it could not: only the
    /// hints were used then.
    pub unread: Option<String>,
}

impl Report {
    /// Adds a secret of `kind` at `rect`. Every line is read twice, so one
    /// found in both readings is the same secret, not another one.
    pub(super) fn add(&mut self, rect: Rect, kind: Kind) {
        let known = self.boxes.iter_mut().find(|(r, _)| r.is_mostly(rect));
        match known {
            Some((known, _)) => *known = known.union(rect),
            None => self.boxes.push((rect, kind)),
        }
    }

    /// How many of each kind, in [`Kind::ALL`]'s order.
    #[must_use]
    pub fn counts(&self) -> Vec<(Kind, usize)> {
        let mut counts = BTreeMap::new();
        for (_, kind) in &self.boxes {
            *counts.entry(*kind).or_insert(0) += 1;
        }
        Kind::ALL
            .iter()
            .filter_map(|k| counts.get(k).map(|n| (*k, *n)))
            .collect()
    }

    /// "2 emails and 1 key", or `None` when nothing was blacked out.
    #[must_use]
    pub fn summary(&self) -> Option<String> {
        let parts: Vec<String> = self
            .counts()
            .into_iter()
            .map(|(kind, n)| match n {
                1 => format!("1 {}", kind.singular()),
                n => format!("{n} {}", kind.plural()),
            })
            .collect();
        match parts.as_slice() {
            [] => None,
            [one] => Some(one.clone()),
            [rest @ .., last] => Some(format!("{} and {last}", rest.join(", "))),
        }
    }
}
