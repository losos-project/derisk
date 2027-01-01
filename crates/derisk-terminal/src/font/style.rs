//! The styles a cell can ask for.

/// Bold, italic, both or neither, as the cell's flags ask.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Style {
    Regular,
    Bold,
    Italic,
    BoldItalic,
}

impl Style {
    #[must_use]
    pub fn new(bold: bool, italic: bool) -> Self {
        match (bold, italic) {
            (false, false) => Self::Regular,
            (true, false) => Self::Bold,
            (false, true) => Self::Italic,
            (true, true) => Self::BoldItalic,
        }
    }

    pub(super) fn bold(self) -> bool {
        matches!(self, Self::Bold | Self::BoldItalic)
    }

    pub(super) fn italic(self) -> bool {
        matches!(self, Self::Italic | Self::BoldItalic)
    }
}
