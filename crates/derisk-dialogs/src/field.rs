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
    secret: bool,
    /// The ID of the field that has to have the same in it.
    repeats: String,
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

    /// Nobody reads what is typed in it, and Enter in it says yes.
    #[must_use]
    pub fn secret(mut self) -> Self {
        self.secret = true;
        self
    }

    /// The same has to be typed in it as in the field `id`.
    #[must_use]
    pub fn repeating(mut self, id: impl Into<String>) -> Self {
        self.repeats = id.into();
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

    /// Whether nobody may read what is typed in it.
    #[must_use]
    pub const fn is_secret(&self) -> bool {
        self.secret
    }

    /// The ID of the field that has to have the same in it, if there is one.
    #[must_use]
    pub fn repeats(&self) -> Option<&str> {
        Some(self.repeats.as_str()).filter(|id| !id.is_empty())
    }

    /// Whether the question can be agreed to with `text` in it.
    #[must_use]
    pub fn takes(&self, text: &str) -> bool {
        !self.needed || !text.trim().is_empty()
    }
}
