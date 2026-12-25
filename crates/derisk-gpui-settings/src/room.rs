//! How wide the parts of a settings row are in the room a window has.

use derisk_gpui_kit::frame::Width;

/// The widths of a row's label, the gap beside it and its control.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Room {
    pub(super) label: f32,
    pub(super) gap: f32,
    pub(super) control: f32,
}

impl Room {
    /// The narrowest a label and a control get. The page scrolls sideways
    /// in a window with no room for both.
    const LABEL: f32 = 110.0;
    const GAP: f32 = 16.0;
    const CONTROL: f32 = 230.0;
    /// What a control keeps while its label and the gap can give way.
    const EASY: f32 = 250.0;
    /// The card's padding and border at both sides of a row.
    const CARD: f32 = 34.0;

    /// The room in a window `window` pixels wide. What is wider than it
    /// needs changes nothing, so rows only give way once they must.
    pub(super) fn new(phone: bool, window: f32) -> Self {
        // The page's margins, and the sidebar where there is one.
        let (wanted, wide, beside) = if phone {
            (Self::LABEL, Self::GAP, 24.0)
        } else {
            (200.0, 40.0, 220.0 + 64.0)
        };
        let row = (window - beside).min(Width::Column.pixels()) - Self::CARD;
        let label = (row - wide - Self::EASY).clamp(Self::LABEL, wanted);
        let gap = (row - label - Self::EASY).clamp(Self::GAP, wide);
        let control = (row - label - gap).max(Self::CONTROL);
        Self {
            label,
            gap,
            control,
        }
    }

    /// `width` pixels, or as many as a control has.
    pub(super) fn fit(self, width: f32) -> f32 {
        width.min(self.control)
    }

    /// The card around rows with these widths.
    pub(super) fn card(self) -> f32 {
        self.label + self.gap + self.control + Self::CARD
    }
}

#[cfg(test)]
mod tests {
    use super::Room;

    /// Checks that `width` is `expected`, but for rounding.
    fn assert_near(width: f32, expected: f32) {
        assert!((width - expected).abs() < 0.01, "{width} is not {expected}");
    }

    #[test]
    fn a_window_as_it_opens_has_room_for_everything() {
        let room = Room::new(false, 960.0);
        assert_eq!((room.label, room.gap), (200.0, 40.0));
        assert_near(room.fit(360.0), 360.0);
        assert_near(room.card(), 676.0);
    }

    #[test]
    fn labels_give_way_before_controls_and_controls_before_scrolling() {
        let narrow = Room::new(false, 760.0);
        assert_eq!((narrow.label, narrow.control), (152.0, 250.0));
        // Still as wide as the page.
        assert_near(narrow.card(), 476.0);
        let half = Room::new(false, 683.0);
        assert_eq!((half.label, half.gap, half.control), (110.0, 16.0, 239.0));
        // Half a laptop's screen fits.
        assert_near(half.card(), 683.0 - 284.0);
        let least = Room::new(false, 600.0);
        assert_eq!((least.label, least.control), (110.0, 230.0));
        assert!(least.card() > 600.0 - 284.0, "the page scrolls sideways");
    }
}
