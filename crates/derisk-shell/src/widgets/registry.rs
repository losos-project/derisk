//! The cards programs registered, and the connections that own them.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::custom::CustomWidget;

/// Most custom widgets the overview shows, so a runaway program cannot push
/// the built-in ones out of reach.
pub const MAX_WIDGETS: usize = 8;

/// The registered custom widgets, in the order they were first registered,
/// and which agent connection, if any, owns each.
#[derive(Clone, Debug, Default)]
pub struct CustomWidgets {
    widgets: Vec<CustomWidget>,
    owners: BTreeMap<String, u64>,
}

impl CustomWidgets {
    /// Registers `widget` for `owner` (none for a headless agent).
    ///
    /// # Errors
    /// [`CustomWidget::check`] refuses it, another connection keeps it
    /// current, or [`MAX_WIDGETS`] are registered already.
    pub fn register(&mut self, widget: CustomWidget, owner: Option<u64>) -> Result<(), String> {
        widget.check()?;
        if let Some(&other) = self.owners.get(&widget.id)
            && Some(other) != owner
        {
            return Err(format!(
                "another connection registered widget {}",
                widget.id
            ));
        }
        match self.widgets.iter().position(|w| w.id == widget.id) {
            Some(i) => self.widgets[i] = widget.clone(),
            None if self.widgets.len() >= MAX_WIDGETS => {
                return Err(format!(
                    "the overview shows at most {MAX_WIDGETS} custom widgets"
                ));
            }
            None => self.widgets.push(widget.clone()),
        }
        match owner {
            Some(owner) => self.owners.insert(widget.id, owner),
            None => self.owners.remove(&widget.id),
        };
        Ok(())
    }

    /// Removes widget `id`, which `owner` registered.
    ///
    /// # Errors
    /// Another connection owns it, or there is no such widget.
    pub fn remove(&mut self, id: &str, owner: Option<u64>) -> Result<(), String> {
        if let Some(&other) = self.owners.get(id)
            && Some(other) != owner
        {
            return Err(format!("another connection registered widget {id}"));
        }
        let before = self.widgets.len();
        self.widgets.retain(|w| w.id != id);
        self.owners.remove(id);
        if self.widgets.len() == before {
            return Err(format!("no widget {id}"));
        }
        Ok(())
    }

    /// Removes the widgets connection `owner` registered, once it has closed:
    /// nobody is left to keep them current or answer their buttons.
    pub fn disown(&mut self, owner: u64) {
        let gone: Vec<String> = self
            .owners
            .iter()
            .filter(|(_, o)| **o == owner)
            .map(|(id, _)| id.clone())
            .collect();
        for id in gone {
            self.widgets.retain(|w| w.id != id);
            self.owners.remove(&id);
        }
    }

    /// The widgets, in the order the overview draws them.
    #[must_use]
    pub fn list(&self) -> &[CustomWidget] {
        &self.widgets
    }

    /// Whether widget `id` has a button that sends `item`.
    #[must_use]
    pub fn has_button(&self, id: &str, item: &str) -> bool {
        self.widgets
            .iter()
            .any(|w| w.id == id && w.has_button(item))
    }

    /// The connection to tell that `item` was pressed on widget `id`: its
    /// owner, when the widget has that button.
    #[must_use]
    pub fn recipient(&self, id: &str, item: &str) -> Option<u64> {
        self.has_button(id, item)
            .then(|| self.owners.get(id).copied())
            .flatten()
    }
}

/// The event line telling a widget's owner that a button was pressed.
#[must_use]
pub fn widget_event(id: &str, item: &str) -> Value {
    json!({"event": "widget", "id": id, "item": item})
}
