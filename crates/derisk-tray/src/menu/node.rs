//! One entry of a menu as its app sends it, and what the bar makes of it.

use std::collections::HashMap;

use derisk_bar::{MenuEntry, MenuMark};
use serde::Deserialize;
use zbus::{OwnedVariant, Type, Variant};

use crate::props::Props;

/// An entry, with those under it: `(ia{sv}av)`.
#[derive(Default, Deserialize, Type)]
pub struct Node {
    id: i32,
    props: HashMap<String, OwnedVariant>,
    children: Vec<OwnedVariant>,
}

impl Node {
    /// The entry a child of another is.
    fn child(value: &OwnedVariant) -> Option<Self> {
        let mut value: &Variant<'_> = value;
        while let Variant::Variant(inner) = value {
            value = inner;
        }
        let Variant::Structure(node) = value else {
            return None;
        };
        let [
            Variant::I32(id),
            Variant::Dict(props),
            Variant::Array(children),
        ] = node.fields()
        else {
            return None;
        };
        let props = props.iter().filter_map(|(name, value)| {
            let Variant::Str(name) = name else {
                return None;
            };
            let value = match value {
                Variant::Variant(value) => value,
                value => value,
            };
            Some((name.as_str().to_owned(), value.try_to_owned().ok()?))
        });
        Some(Self {
            id: *id,
            props: props.collect(),
            children: children
                .iter()
                .filter_map(|child| child.try_to_owned().ok())
                .collect(),
        })
    }

    /// Its ID, which the app knows it by.
    #[must_use]
    pub fn id(&self) -> i32 {
        self.id
    }

    /// The entries right under it.
    pub fn children(&self) -> impl Iterator<Item = Self> + '_ {
        self.children.iter().filter_map(Self::child)
    }

    /// Whether it opens a menu.
    #[must_use]
    pub fn opens(&self) -> bool {
        let display = self.props.get("children-display").map(|value| &**value);
        matches!(display, Some(Variant::Str(display)) if display.as_str() == "submenu")
    }

    /// What is under it, with a line only between two entries.
    #[must_use]
    pub fn entries(&self) -> Vec<MenuEntry> {
        let mut entries = Vec::new();
        for entry in self.children() {
            let Some(entry) = entry.entry() else { continue };
            let line = |entry: &MenuEntry| matches!(entry, MenuEntry::Separator);
            if !line(&entry) || entries.last().is_some_and(|last| !line(last)) {
                entries.push(entry);
            }
        }
        if let Some(MenuEntry::Separator) = entries.last() {
            entries.pop();
        }
        entries
    }

    /// It as the bar shows it, or `None` when it is hidden.
    #[must_use]
    pub fn entry(self) -> Option<MenuEntry> {
        let opens = self.opens();
        let props = Props(self.props);
        if props.flag("visible") == Some(false) {
            return None;
        }
        if props.text("type") == Some("separator") {
            return Some(MenuEntry::Separator);
        }
        let label = Self::plain(props.text("label").unwrap_or_default());
        let enabled = props.flag("enabled") != Some(false);
        let node = Self {
            props: HashMap::new(),
            ..self
        };
        if enabled && opens {
            let entries = node.entries();
            return Some(MenuEntry::Submenu { label, entries });
        }
        Some(MenuEntry::Item {
            id: node.id.to_string(),
            label,
            shortcut: Self::shortcut(&props),
            enabled,
            mark: props.text("toggle-type").map(|kind| {
                let on = props.number("toggle-state") == Some(1);
                if kind == "radio" {
                    MenuMark::Choice(on)
                } else {
                    MenuMark::Switch(on)
                }
            }),
        })
    }

    /// `label` without the underscore before the letter that picks it; two
    /// of them stand for one.
    #[must_use]
    pub fn plain(label: &str) -> String {
        let mut letters = label.chars();
        let mut plain = String::new();
        while let Some(letter) = letters.next() {
            plain.extend(if letter == '_' {
                letters.next()
            } else {
                Some(letter)
            });
        }
        plain
    }

    /// The first of its shortcuts, `aas`, as the bar writes them.
    fn shortcut(props: &Props) -> Option<String> {
        let Variant::Array(keys) = props.list("shortcut").first()? else {
            return None;
        };
        let keys = keys.iter().filter_map(|key| match key {
            Variant::Str(key) if key.as_str() == "Control" => Some("Ctrl"),
            Variant::Str(key) => Some(key.as_str()),
            _ => None,
        });
        Some(keys.collect::<Vec<_>>().join("+")).filter(|keys| !keys.is_empty())
    }
}

#[cfg(test)]
mod tests;
