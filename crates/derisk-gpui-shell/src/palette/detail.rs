//! What a row of the palette says beside its name.

/// More about a row, in the colour that it asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Detail {
    /// What an app says about itself, in gray.
    About(String),
    /// Anything else, in the palette's ink.
    State(String),
}

impl Detail {
    /// The words.
    #[must_use]
    pub fn text(&self) -> &str {
        match self {
            Self::About(text) | Self::State(text) => text,
        }
    }
}
