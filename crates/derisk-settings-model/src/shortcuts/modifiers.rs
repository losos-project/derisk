//! The keys that are held while another is pressed.

use std::fmt;

/// A key that is held while another is pressed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Modifier {
    /// Super (logo) key.
    Super,
    /// Control.
    Ctrl,
    /// Alt.
    Alt,
    /// Shift.
    Shift,
}

impl Modifier {
    /// Every modifier, in the order they are written.
    pub const ALL: [Self; 4] = [Self::Super, Self::Ctrl, Self::Alt, Self::Shift];

    /// Reads a modifier's name, in any case.
    pub(super) fn parse(text: &str) -> Option<Self> {
        match text.to_ascii_lowercase().as_str() {
            "super" | "logo" | "meta" | "win" => Some(Self::Super),
            "ctrl" | "control" => Some(Self::Ctrl),
            "alt" => Some(Self::Alt),
            "shift" => Some(Self::Shift),
            _ => None,
        }
    }

    /// Its name, as shortcuts are written with it.
    const fn name(self) -> &'static str {
        match self {
            Self::Super => "Super",
            Self::Ctrl => "Ctrl",
            Self::Alt => "Alt",
            Self::Shift => "Shift",
        }
    }

    /// Its bit in [`Modifiers`].
    const fn bit(self) -> u8 {
        match self {
            Self::Super => 1,
            Self::Ctrl => 2,
            Self::Alt => 4,
            Self::Shift => 8,
        }
    }
}

/// Which modifiers are held, a bit for each.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub struct Modifiers(u8);

impl Modifiers {
    /// Nothing is held.
    #[must_use]
    pub const fn none() -> Self {
        Self(0)
    }

    /// These and `modifier`.
    #[must_use]
    pub const fn with(self, modifier: Modifier) -> Self {
        Self(self.0 | modifier.bit())
    }

    /// Whether `modifier` is held.
    #[must_use]
    pub const fn has(self, modifier: Modifier) -> bool {
        self.0 & modifier.bit() != 0
    }
}

impl FromIterator<Modifier> for Modifiers {
    fn from_iter<I: IntoIterator<Item = Modifier>>(held: I) -> Self {
        held.into_iter().fold(Self::none(), Self::with)
    }
}

impl fmt::Display for Modifiers {
    /// Each one held with a `+` after it, as they stand before a key.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for modifier in Modifier::ALL {
            if self.has(modifier) {
                write!(f, "{}+", modifier.name())?;
            }
        }
        Ok(())
    }
}
