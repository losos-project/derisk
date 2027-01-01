//! The PIN page's choice.

use derisk_words::t;

/// The shortest PIN the backend takes (losos-installer's encrypt.rs).
pub const MIN_PIN: usize = 6;

/// Whether to ask for a PIN, and what was typed.
#[derive(Clone, Debug, Default)]
pub struct PinChoice {
    /// Whether the computer is to ask for one.
    pub wanted: bool,
    /// The PIN.
    pub pin: String,
    /// The PIN again.
    pub again: String,
}

impl PinChoice {
    /// Why the page cannot go on yet, if it cannot.
    #[must_use]
    pub fn problem(&self) -> Option<&'static str> {
        if !self.wanted {
            None
        } else if self.pin.chars().count() < MIN_PIN {
            Some(t!("The PIN needs at least 6 characters."))
        } else if self.pin.chars().any(char::is_control) {
            Some(t!("The PIN cannot hold a line break or a tab."))
        } else if self.pin != self.again {
            Some(t!("The two PINs are not the same."))
        } else {
            None
        }
    }

    /// The PIN to send, when one was asked for.
    #[must_use]
    pub fn chosen(&self) -> Option<String> {
        (self.wanted && self.problem().is_none()).then(|| self.pin.clone())
    }
}
