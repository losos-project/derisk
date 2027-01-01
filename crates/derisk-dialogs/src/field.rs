//! A text the person can change before they say yes.

use alloc::string::String;

use serde::{Deserialize, Serialize};

/// A line of text in the dialog, such as the name an app is told.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Field {
    id: String,
    label: String,
    value: String,
    needed: bool,
    fixed: bool,
}

impl Field {
    /// The field `id`, called `label`, with `value` in it at first.
    pub fn new(id: impl Into<String>, label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: value.into(),
            ..Self::default()
        }
    }

    /// There is no yes while it is empty.
    #[must_use]
    pub fn needed(mut self) -> Self {
        self.needed = true;
        self
    }

    /// The person sees it and cannot change it.
    #[must_use]
    pub fn fixed(mut self) -> Self {
        self.fixed = true;
        self
    }

    /// What the answer calls it.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// What the person reads beside it.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// What is in it at first.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Whether the person cannot change it.
    #[must_use]
    pub const fn is_fixed(&self) -> bool {
        self.fixed
    }

    /// Whether the question can be agreed to with `text` in it.
    #[must_use]
    pub fn takes(&self, text: &str) -> bool {
        !self.needed || !text.trim().is_empty()
    }
}
