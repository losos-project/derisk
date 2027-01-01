//! Which row Enter runs.

use crate::palette::{Category, Entry};

/// The picked row. Rows come and go while the palette is open, so once the
/// person has seen one picked it is known by its key.
#[derive(Debug, Default)]
pub(super) enum Pick {
    /// The best one.
    #[default]
    Best,
    /// The one in this place.
    At(usize),
    /// The one with this key, which was last in this place.
    Row(usize, String),
}

impl Pick {
    /// Finds the picked one among `rows`. With nothing `typed` the best is
    /// the first that is not a notification, as those are listed on top.
    pub(super) fn settle(&mut self, rows: &[Entry], typed: bool) {
        let meant = |row: &Entry| typed || row.category != Category::Notification;
        let at = match self {
            Self::Best => rows.iter().position(meant).unwrap_or(0),
            Self::At(at) => *at,
            Self::Row(at, key) => {
                let found = rows.iter().position(|row| row.key() == *key);
                found.unwrap_or(*at)
            }
        };
        let at = at.min(rows.len().saturating_sub(1));
        *self = match rows.get(at) {
            Some(row) => Self::Row(at, row.key()),
            None => Self::Best,
        };
    }

    /// Its place when it was last settled.
    pub(super) fn place(&self) -> usize {
        match self {
            Self::Best => 0,
            Self::At(at) | Self::Row(at, _) => *at,
        }
    }
}
