//! What is asked.

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::{Choice, Field};

/// What an app needs a yes for.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Question {
    app: String,
    window: String,
    name: String,
    warning: String,
    title: String,
    subtitle: String,
    body: String,
    grant: String,
    deny: String,
    icon: String,
    picture: usize,
    fields: Vec<Field>,
    choices: Vec<Choice>,
}

impl Question {
    /// The question itself, the dialog's heading.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    /// The ID of the app that asks, and its window as portals name one.
    /// Either is empty when nobody knows it.
    #[must_use]
    pub fn from_app(mut self, app: impl Into<String>, window: impl Into<String>) -> Self {
        self.app = app.into();
        self.window = window.into();
        self
    }

    /// What the dialog's window is called, if not the usual.
    #[must_use]
    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// What went wrong the last time.
    #[must_use]
    pub fn warning(mut self, warning: impl Into<String>) -> Self {
        self.warning = warning.into();
        self
    }

    /// The line under the heading, and the one under that.
    #[must_use]
    pub fn because(mut self, subtitle: impl Into<String>, body: impl Into<String>) -> Self {
        self.subtitle = subtitle.into();
        self.body = body.into();
        self
    }

    /// The words on the buttons for yes and no; the usual ones where empty.
    #[must_use]
    pub fn buttons(mut self, grant: impl Into<String>, deny: impl Into<String>) -> Self {
        self.grant = grant.into();
        self.deny = deny.into();
        self
    }

    /// The icon beside the question, by its name in the icon theme.
    #[must_use]
    pub fn icon(mut self, name: impl Into<String>) -> Self {
        self.icon = name.into();
        self
    }

    /// One more text the person can change.
    #[must_use]
    pub fn field(mut self, field: Field) -> Self {
        self.fields.push(field);
        self
    }

    /// What else the app asks along with it.
    #[must_use]
    pub fn choices(mut self, choices: impl IntoIterator<Item = Choice>) -> Self {
        self.choices.extend(choices);
        self
    }

    /// Has the picture in the `length` bytes that follow the question stand
    /// beside it in place of the icon.
    #[must_use]
    pub const fn picture(mut self, length: usize) -> Self {
        self.picture = length;
        self
    }
}

/// What the dialog shows.
impl Question {
    /// The ID of the app that asks.
    #[must_use]
    pub fn app(&self) -> &str {
        &self.app
    }

    /// The app's window, as portals name one.
    #[must_use]
    pub fn window(&self) -> &str {
        &self.window
    }

    /// What its window is called, if not the usual.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        Some(self.name.as_str()).filter(|name| !name.is_empty())
    }

    /// What went wrong the last time, if anything.
    #[must_use]
    pub fn trouble(&self) -> Option<&str> {
        Some(self.warning.as_str()).filter(|line| !line.is_empty())
    }

    /// The heading.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The line under it.
    #[must_use]
    pub fn subtitle(&self) -> &str {
        &self.subtitle
    }

    /// The line under that.
    #[must_use]
    pub fn body(&self) -> &str {
        &self.body
    }

    /// The word for yes, if it is not the usual one.
    #[must_use]
    pub fn grant(&self) -> Option<&str> {
        Some(self.grant.as_str()).filter(|word| !word.is_empty())
    }

    /// The word for no, if it is not the usual one.
    #[must_use]
    pub fn deny(&self) -> Option<&str> {
        Some(self.deny.as_str()).filter(|word| !word.is_empty())
    }

    /// The name of its icon, if it has one.
    #[must_use]
    pub fn icon_name(&self) -> Option<&str> {
        Some(self.icon.as_str()).filter(|name| !name.is_empty())
    }

    /// How many bytes of a picture follow.
    #[must_use]
    pub const fn picture_length(&self) -> usize {
        self.picture
    }

    /// The texts the person can change.
    #[must_use]
    pub fn fields(&self) -> &[Field] {
        &self.fields
    }

    /// What else is asked.
    #[must_use]
    pub fn asked(&self) -> &[Choice] {
        &self.choices
    }
}
