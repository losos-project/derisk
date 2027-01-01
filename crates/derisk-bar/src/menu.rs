//! Menus: the focused window's, and a tray item's.

use serde::{Deserialize, Serialize};

/// One entry in a menu.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MenuEntry {
    /// An activatable item. `id` is sent back to the app when chosen.
    Item {
        /// Identifier reported on activation.
        id: String,
        /// Visible text.
        label: String,
        /// Optional shortcut hint, e.g. `Ctrl+S`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        shortcut: Option<String>,
        /// Disabled items are shown but cannot be chosen.
        #[serde(default = "enabled")]
        enabled: bool,
        /// What it shows, for an item that sets something.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mark: Option<MenuMark>,
    },
    /// A nested menu.
    Submenu {
        /// Visible text.
        label: String,
        /// Child entries.
        entries: Vec<MenuEntry>,
    },
    /// A divider.
    Separator,
}

/// What an item that sets something shows. None has a check mark.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MenuMark {
    /// Turns something on and off.
    Switch(bool),
    /// One of several, of which one is chosen.
    Choice(bool),
}

fn enabled() -> bool {
    true
}

impl MenuEntry {
    /// An enabled item without a shortcut.
    pub fn item(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self::Item {
            id: id.into(),
            label: label.into(),
            shortcut: None,
            enabled: true,
            mark: None,
        }
    }

    /// Adds a shortcut hint to an item; other entries are returned unchanged.
    #[must_use]
    pub fn with_shortcut(mut self, hint: impl Into<String>) -> Self {
        if let Self::Item { shortcut, .. } = &mut self {
            *shortcut = Some(hint.into());
        }
        self
    }
}

/// A top-level menu such as "File".
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Menu {
    /// Title shown in the bar.
    pub title: String,
    /// Entries.
    pub entries: Vec<MenuEntry>,
}
