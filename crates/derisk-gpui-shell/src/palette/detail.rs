//! What a row of the palette says beside its name.

use super::Row;

/// More about a row, in the colour that it asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Detail {
    /// What an app says about itself, in gray.
    About(String),
    /// Anything else, in the palette's ink.
    State(String),
    /// Whose a notification is and when it came in. Its row can be dismissed.
    Came(String),
}

impl Row {
    /// Whether it is a notification, which can be dismissed.
    pub(super) const fn dismisses(&self) -> bool {
        matches!(self.detail, Detail::Came(_))
    }
}

impl Detail {
    /// The words.
    #[must_use]
    pub fn text(&self) -> &str {
        match self {
            Self::About(text) | Self::State(text) | Self::Came(text) => text,
        }
    }
}
