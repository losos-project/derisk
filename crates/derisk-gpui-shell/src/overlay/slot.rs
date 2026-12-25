//! Where each part of an overlay is in its window, as the title says it: the
//! session paints the parts one by one, wherever they belong.

use std::{cell::RefCell, fmt, rc::Rc, str::FromStr};

use gpui::{IntoElement, Styled, canvas};

use super::{Overlay, Title};

/// A part's place in the window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    /// Which part it is.
    pub id: u64,
    /// Its top edge.
    pub top: f32,
    /// How high it is.
    pub height: f32,
}

impl Slot {
    /// The title of `V`'s window when its parts are at `slots`.
    #[must_use]
    pub fn title<V: Overlay>(slots: &[Self]) -> String {
        let slots: Vec<_> = slots.iter().map(ToString::to_string).collect();
        Title::of::<V>(&slots.join(" "))
    }

    /// Where the parts are in the window with this title, if it is `V`'s.
    #[must_use]
    pub fn of<V: Overlay>(title: &str) -> Vec<Self> {
        let slots = Title::state::<V>(title).unwrap_or_default();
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

/// Notes the slots while the window is drawn.
#[derive(Clone, Default)]
pub(crate) struct Slots(Rc<RefCell<Vec<Slot>>>);

impl Slots {
    /// Forgets where the parts were.
    pub(crate) fn clear(&self) {
        self.0.borrow_mut().clear();
    }

    /// A child of part `id` that notes where that is drawn.
    pub(crate) fn note(&self, id: u64) -> impl IntoElement {
        let slots = self.0.clone();
        canvas(
            move |bounds, _, _| {
                slots.borrow_mut().push(Slot {
                    id,
                    top: bounds.origin.y.as_f32(),
                    height: bounds.size.height.as_f32(),
                });
            },
            |_, (), _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    /// The title that says where the parts are.
    pub(crate) fn title<V: Overlay>(&self) -> String {
        Slot::title::<V>(&self.0.borrow())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::CardsView;

    #[test]
    fn a_title_says_where_the_parts_are() {
        let slot = |id, top, height| Slot { id, top, height };
        let slots = [slot(7, 0.0, 73.0), slot(3, 73.0, 144.5)];
        let of = Slot::of::<CardsView>;
        assert_eq!(of(&Slot::title::<CardsView>(&slots)), slots);
        assert_eq!(of(&Slot::title::<CardsView>(&[])), []);
        assert_eq!(of("Danube 1:2:3"), []);
    }
}
