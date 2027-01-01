//! What the keys of a layout type.

use xkbcommon::xkb::{Context, KEYMAP_COMPILE_NO_FLAGS, Keycode, Keymap, Keysym};

use super::Layout;

/// A layout, compiled.
pub(super) struct Keys(Keymap);

impl Keys {
    /// The key right of T on a US keyboard, by XKB's name for its place.
    const RIGHT_OF_T: &str = "AD06";
    /// The first key of the bottom row.
    const BOTTOM_LEFT: &str = "AB01";

    /// `layout`'s keys, or `None` when xkbcommon cannot compile it.
    pub fn of(context: &Context, layout: &Layout) -> Option<Self> {
        let (name, variant) = (layout.name.as_str(), layout.variant.as_str());
        let flags = KEYMAP_COMPILE_NO_FLAGS;
        Keymap::new_from_names(context, "", "", name, variant, None, flags).map(Self)
    }

    fn codes(&self) -> impl Iterator<Item = Keycode> {
        (self.0.min_keycode().raw()..=self.0.max_keycode().raw()).map(Keycode::new)
    }

    fn levels(&self, key: Keycode) -> Vec<&[Keysym]> {
        (0..self.0.num_levels_for_key(key, 0))
            .map(|level| self.0.key_get_syms_by_level(key, 0, level))
            .collect()
    }

    /// Whether the key at `place` types `letter` without a modifier.
    fn types(&self, place: &str, letter: char) -> bool {
        self.0.key_by_name(place).is_some_and(|key| {
            self.levels(key)
                .first()
                .is_some_and(|syms| **syms == [Keysym::from_char(letter)])
        })
    }

    /// Whether Z and Y are where QWERTZ has them.
    pub fn qwertz(&self) -> bool {
        self.types(Self::RIGHT_OF_T, 'z') && self.types(Self::BOTTOM_LEFT, 'y')
    }

    /// Whether Y and Z are where QWERTY has them.
    pub fn qwerty(&self) -> bool {
        self.types(Self::RIGHT_OF_T, 'y') && self.types(Self::BOTTOM_LEFT, 'z')
    }

    /// Whether a to z can all be typed without a modifier: a user name is
    /// made of these.
    pub fn latin(&self) -> bool {
        ('a'..='z').all(|letter| {
            let wanted = [Keysym::from_char(letter)];
            self.codes()
                .any(|key| self.levels(key).first().is_some_and(|s| **s == wanted))
        })
    }

    /// How many keys type something else than in `other`.
    pub fn differences(&self, other: &Self) -> usize {
        self.codes()
            .filter(|&key| self.levels(key) != other.levels(key))
            .count()
    }
}
