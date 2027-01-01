//! The keys, the pages and shift states they are shown in, and what they
//! type.

use super::Keyboard;
use derisk_words::t;

/// A key on the keyboard.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Key {
    /// Types a character (shifted on the letter page when shift is on).
    Char(char),
    /// Shift for one letter; twice in a row locks it.
    Shift,
    /// Deletes the character before the cursor.
    Backspace,
    /// Switches between the letter and symbol pages.
    Page,
    /// Types a space and finishes the word.
    Space,
    /// Return.
    Enter,
}

impl Key {
    /// The symbolic icon the key shows instead of a label, if any (see
    /// `derisk_shell_ui::icons`). Caps Lock shows as a lit Shift.
    #[must_use]
    pub fn icon(self) -> Option<&'static str> {
        match self {
            Self::Shift => Some("keyboard-shift-filled"),
            Self::Backspace => Some("edit-clear"),
            _ => None,
        }
    }

    /// What the key shows, given the keyboard's state, unless it has an
    /// [`icon`](Self::icon).
    #[must_use]
    pub fn label(self, keyboard: &Keyboard) -> String {
        match self {
            Self::Char(c) => keyboard.shifted(c).to_string(),
            Self::Shift | Self::Backspace => String::new(),
            Self::Page => match keyboard.page {
                Page::Letters => "?123".into(),
                Page::Symbols => "ABC".into(),
            },
            Self::Space => "space".into(),
            Self::Enter => "enter".into(),
        }
    }

    /// The name assistive tools read out.
    #[must_use]
    pub fn name(self) -> String {
        match self {
            Self::Char(c) => c.to_string(),
            Self::Shift => "Shift".into(),
            Self::Backspace => t!("Backspace").into(),
            Self::Page => t!("Switch letters and symbols").into(),
            Self::Space => t!("Space").into(),
            Self::Enter => t!("Enter").into(),
        }
    }
}

/// Which keys are showing.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Page {
    /// QWERTY letters.
    #[default]
    Letters,
    /// Digits and punctuation.
    Symbols,
}

/// The shift state.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Shift {
    /// Lower case.
    #[default]
    Off,
    /// The next letter is upper case.
    Once,
    /// Every letter is upper case.
    Lock,
}

/// What a key press does to the focused text field.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Output {
    /// Insert text at the cursor.
    Text(String),
    /// Delete the character before the cursor.
    Backspace,
    /// Return.
    Enter,
}
