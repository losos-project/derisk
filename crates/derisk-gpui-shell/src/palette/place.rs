//! The rows a row stands for, under it.

use super::Row;

/// How a row stands to those around it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// On its own.
    Alone,
    /// It stands for more rows, which are not listed.
    Folded,
    /// The rows it stands for follow it.
    Open,
    /// It is one of the rows of the open one above it.
    Within,
}

impl Place {
    /// Whether the rows it stands for are listed, if it does for any.
    pub(super) fn is_open(self) -> Option<bool> {
        match self {
            Self::Folded => Some(false),
            Self::Open => Some(true),
            Self::Alone | Self::Within => None,
        }
    }

    /// The row to show too once row `at` of `rows` has opened: one of its
    /// own, or the last of them when they are few.
    pub(super) fn shown(rows: &[Row], at: usize) -> usize {
        let under = rows.iter().skip(at + 1);
        at + under
            .take(Self::glimpse())
            .take_while(|row| row.place == Self::Within)
            .count()
    }

    /// How many of its rows an opened one shows at least.
    const fn glimpse() -> usize {
        5
    }
}
