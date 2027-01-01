//! What the person answered.

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

/// A yes or a no, and what they left in the dialog.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Answer {
    granted: bool,
    fields: Vec<(String, String)>,
    choices: Vec<(String, String)>,
}

impl Answer {
    /// A no, which says nothing else.
    #[must_use]
    pub fn no() -> Self {
        Self::default()
    }

    /// A yes, with each field's ID and text, and each choice's ID and the ID
    /// of the option that is on.
    #[must_use]
    pub const fn yes(fields: Vec<(String, String)>, choices: Vec<(String, String)>) -> Self {
        Self {
            granted: true,
            fields,
            choices,
        }
    }

    /// Whether it is a yes.
    #[must_use]
    pub const fn is_yes(&self) -> bool {
        self.granted
    }

    /// The text of the field `id`, or nothing when there is no such field.
    #[must_use]
    pub fn field(&self, id: &str) -> &str {
        let mut fields = self.fields.iter();
        fields
            .find(|(field, _)| field == id)
            .map_or("", |(_, text)| text)
    }

    /// Each choice's ID, and the ID of the option that is on.
    #[must_use]
    pub fn choices(&self) -> &[(String, String)] {
        &self.choices
    }
}
