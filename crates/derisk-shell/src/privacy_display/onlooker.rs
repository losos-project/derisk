//! Whether someone else is looking, from the lines the face counter prints.

use std::time::{Duration, Instant};

/// How many searches in a row must see a second face before the screen is
/// covered: one could be a face on a poster caught at an angle.
pub const ONLOOKER_SEARCHES: u32 = 2;

/// How long without a second face before the cover lifts.
pub const CLEAR_AFTER: Duration = Duration::from_millis(1500);

/// A line of the helper's output.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Report {
    /// How many faces the last search found.
    Faces(u32),
    /// There is no camera; the helper has exited.
    NoCamera,
}

impl Report {
    /// The report `line` makes, if it is one.
    pub fn parse(line: &str) -> Option<Self> {
        match line.trim().split_once(' ')? {
            ("faces", n) => n.parse().ok().map(Self::Faces),
            ("camera", "none") => Some(Self::NoCamera),
            _ => None,
        }
    }
}

/// Whether someone besides the user is looking, from the face counts.
#[derive(Clone, Copy, Debug, Default)]
pub struct Onlooker {
    /// Whether any search has reported yet.
    searched: bool,
    /// Searches in a row that saw a second face.
    streak: u32,
    /// When a second face was last seen.
    seen: Option<Instant>,
}

impl Onlooker {
    /// Takes the count of one search at `now`.
    pub fn faces(&mut self, faces: u32, now: Instant) {
        self.searched = true;
        if faces >= 2 {
            self.streak = self.streak.saturating_add(1);
            if self.streak >= ONLOOKER_SEARCHES {
                self.seen = Some(now);
            }
        } else {
            self.streak = 0;
        }
    }

    /// Whether someone else is looking at `now`.
    #[must_use]
    pub fn looking(&self, now: Instant) -> bool {
        self.seen
            .is_some_and(|seen| now.saturating_duration_since(seen) < CLEAR_AFTER)
    }

    /// Whether it cannot yet say nobody else is looking: no search has
    /// reported, or the last saw a second face that is not yet confirmed.
    #[must_use]
    pub fn unsure(&self) -> bool {
        !self.searched || self.streak > 0
    }
}
