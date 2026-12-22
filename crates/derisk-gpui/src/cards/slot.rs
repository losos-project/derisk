//! Where each card is in the window, as its title says it.

use std::{fmt, str::FromStr};

use super::CardsView;
use crate::overlay::Title;

/// A card's place in the window, which is as wide as the cards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    /// Whose card it is.
    pub id: u32,
    /// Its top edge.
    pub top: f32,
    /// How high it is.
    pub height: f32,
}

impl Slot {
    /// The window's title when the cards are at `slots`.
    #[must_use]
    pub fn title(slots: &[Self]) -> String {
        let slots: Vec<_> = slots.iter().map(ToString::to_string).collect();
        Title::of::<CardsView>(&slots.join(" "))
    }

    /// Where the cards are in the window with this title.
    #[must_use]
    pub fn of(title: &str) -> Vec<Self> {
        let slots = Title::state::<CardsView>(title).unwrap_or_default();
        slots.split(' ').filter_map(|s| s.parse().ok()).collect()
    }
}

impl fmt::Display for Slot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}:{}", self.id, self.top, self.height)
    }
}

impl FromStr for Slot {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, ()> {
        let mut parts = s.split(':');
        let mut part = || parts.next().ok_or(());
        Ok(Self {
            id: part()?.parse().map_err(drop)?,
            top: part()?.parse().map_err(drop)?,
            height: part()?.parse().map_err(drop)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_says_where_the_cards_are() {
        let slot = |id, top, height| Slot { id, top, height };
        let slots = [slot(7, 0.0, 73.0), slot(3, 73.0, 144.5)];
        assert_eq!(Slot::of(&Slot::title(&slots)), slots);
        assert_eq!(Slot::of(&Slot::title(&[])), []);
        assert_eq!(Slot::of("Danube 1:2:3"), []);
    }
}
