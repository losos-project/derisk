//! One card a program registers, and the limits it is held to.

use serde::{Deserialize, Serialize};

/// Most rows in one widget.
pub const MAX_ROWS: usize = 12;
/// Longest ID, title, label or line of text, in characters.
pub const MAX_TEXT: usize = 200;

/// One custom card.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CustomWidget {
    /// Stable name, unique on the desktop; also what events carry.
    pub id: String,
    /// Heading, drawn like the built-in cards' ("Notes", "Services").
    pub title: String,
    /// Symbolic icon by freedesktop name, drawn beside the title.
    #[serde(default)]
    pub icon: Option<String>,
    /// Content, top to bottom.
    #[serde(default)]
    pub rows: Vec<WidgetRow>,
}

/// One line of a [`CustomWidget`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WidgetRow {
    /// A line of text.
    Text {
        /// What it says.
        text: String,
        /// Drawn in the theme's secondary color, for hints and captions.
        #[serde(default)]
        dim: bool,
    },
    /// A bar filled from 0.0 to 1.0.
    Progress {
        /// How full.
        value: f32,
        /// Text on the bar.
        #[serde(default)]
        label: Option<String>,
    },
    /// A button; pressing it sends `item` to the widget's owner.
    Button {
        /// Its text.
        label: String,
        /// What the owner is told was pressed.
        item: String,
    },
}

impl CustomWidget {
    /// Refuses a widget the overview would draw badly or that could crowd it.
    ///
    /// # Errors
    /// The ID is empty or too long, there are too many rows, or a text is
    /// too long.
    pub fn check(&self) -> Result<(), String> {
        let long = |s: &str| s.chars().count() > MAX_TEXT;
        if self.id.is_empty() || long(&self.id) {
            return Err("widget id must be 1 to 200 characters".into());
        }
        if long(&self.title) || self.icon.as_deref().is_some_and(long) {
            return Err("widget title or icon too long".into());
        }
        if self.rows.len() > MAX_ROWS {
            return Err(format!("a widget has at most {MAX_ROWS} rows"));
        }
        for row in &self.rows {
            let too_long = match row {
                WidgetRow::Text { text, .. } => long(text),
                WidgetRow::Progress { label, .. } => label.as_deref().is_some_and(long),
                WidgetRow::Button { label, item } => long(label) || long(item),
            };
            if too_long {
                return Err(format!("widget text is at most {MAX_TEXT} characters"));
            }
        }
        Ok(())
    }

    pub(super) fn has_button(&self, item: &str) -> bool {
        self.rows
            .iter()
            .any(|r| matches!(r, WidgetRow::Button { item: i, .. } if i == item))
    }
}
