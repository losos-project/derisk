//! Builders for the rows a plugin returns.

use crate::{Category, Entry, Position, Value};

impl Entry {
    /// A catalog row running `actions`, with no detail, keywords or
    /// shortcut.
    pub fn new(
        category: Category,
        icon: &str,
        title: impl Into<String>,
        actions: &[Value],
    ) -> Self {
        Self {
            category,
            title: title.into(),
            detail: String::new(),
            keywords: String::new(),
            icon: icon.to_owned(),
            shortcut: None,
            actions: actions.iter().map(Value::to_string).collect(),
            confirm: false,
            position: Position::Bottom,
        }
    }

    /// Sets the secondary text.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }

    /// Sets extra search terms.
    #[must_use]
    pub fn keywords(mut self, keywords: impl Into<String>) -> Self {
        self.keywords = keywords.into();
        self
    }

    /// Sets the shortcut hint.
    #[must_use]
    pub fn shortcut(mut self, shortcut: Option<impl Into<String>>) -> Self {
        self.shortcut = shortcut.map(Into::into);
        self
    }

    /// Asks for a second Enter.
    #[must_use]
    pub fn confirm(mut self, confirm: bool) -> Self {
        self.confirm = confirm;
        self
    }

    /// Places a `query` row.
    #[must_use]
    pub fn at(mut self, position: Position) -> Self {
        self.position = position;
        self
    }

    /// The row's actions, parsed back, for tests.
    #[must_use]
    pub fn parsed_actions(&self) -> Vec<Value> {
        self.actions
            .iter()
            .filter_map(|a| serde_json::from_str(a).ok())
            .collect()
    }
}
