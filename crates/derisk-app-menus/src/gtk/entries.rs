//! The menus as the bar shows them.

use std::collections::HashMap;

use derisk_bar::{Menu, MenuEntry};

use super::{
    action::{Actions, Picked},
    model::{Id, Line, Model},
};
use crate::room::Room;

/// Puts the entries together.
pub(super) struct Entries<'menus> {
    model: &'menus Model,
    actions: &'menus [Actions],
    /// What each entry does, by its ID.
    pub(super) picks: HashMap<String, Picked>,
    /// How many lines may still be read: lists can lead back to themselves.
    left: usize,
}

impl<'menus> Entries<'menus> {
    pub(super) fn of(model: &'menus Model, actions: &'menus [Actions]) -> Self {
        Self {
            model,
            actions,
            picks: HashMap::new(),
            left: Room::MOST,
        }
    }

    /// The menus of the bar.
    pub(super) fn menus(&mut self) -> Vec<Menu> {
        let entries = self.list(Model::BAR, 0).into_iter();
        let menus = entries.filter_map(|entry| match entry {
            MenuEntry::Submenu { label, entries } => Some(Menu {
                title: label,
                entries,
            }),
            // One that does something itself is a menu of itself.
            MenuEntry::Item { ref label, .. } => Some(Menu {
                title: label.clone(),
                entries: vec![entry],
            }),
            MenuEntry::Separator => None,
        });
        menus.collect()
    }

    /// The entries of `list`, which is `deep` in others.
    fn list(&mut self, list: Id, deep: usize) -> Vec<MenuEntry> {
        let mut entries: Vec<MenuEntry> = Vec::new();
        // A line goes between a section and what is beside it.
        let mut ended = false;
        if deep > 2 * Room::DEEPEST {
            return entries;
        }
        for line in self.model.lines(list) {
            let Some(left) = self.left.checked_sub(1) else {
                break;
            };
            self.left = left;
            let section = Model::section(line);
            let more = match section {
                Some(section) => self.list(section, deep + 1),
                None => self.entry(line, deep).into_iter().collect(),
            };
            if more.is_empty() {
                continue;
            }
            if !entries.is_empty() && (ended || section.is_some()) {
                entries.push(MenuEntry::Separator);
            }
            ended = section.is_some();
            entries.extend(more);
        }
        entries
    }

    /// The entry a line is, unless it is hidden.
    fn entry(&mut self, line: &Line, deep: usize) -> Option<MenuEntry> {
        let label = Model::label(line);
        if let Some(menu) = Model::menu(line) {
            let entries = self.list(menu, deep + 1);
            return Some(MenuEntry::Submenu { label, entries });
        }
        let picked = Picked::of(line)?;
        let state = self
            .actions
            .iter()
            .find_map(|actions| actions.state(&picked));
        let hidden = match Model::text(line, "hidden-when") {
            Some("action-missing") => state.is_none(),
            Some("action-disabled") => state.is_none_or(|(enabled, _)| !enabled),
            _ => false,
        };
        if hidden {
            return None;
        }
        let (enabled, checked) = state.unwrap_or_default();
        let id = picked.id();
        self.picks.insert(id.clone(), picked);
        Some(MenuEntry::Item {
            id,
            label,
            shortcut: Model::text(line, "accel").and_then(Self::shortcut),
            enabled,
            checked,
        })
    }

    /// A shortcut as the bar writes it: `<Primary><Shift>s` is
    /// `Ctrl+Shift+S`.
    fn shortcut(accel: &str) -> Option<String> {
        let mut keys = Vec::new();
        let mut rest = accel;
        while let Some((modifier, after)) = rest
            .strip_prefix('<')
            .and_then(|modifier| modifier.split_once('>'))
        {
            keys.push(match modifier {
                "Primary" | "Control" | "Ctrl" | "Ctl" => "Ctrl",
                "Mod1" => "Alt",
                other => other,
            });
            rest = after;
        }
        let key = match rest.len() {
            0 => return None,
            1 => rest.to_uppercase(),
            _ => rest.replace('_', " "),
        };
        keys.push(&key);
        Some(keys.join("+"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcuts_read_as_the_bar_writes_them() {
        let keys = |accel| Entries::shortcut(accel);
        assert_eq!(keys("<Primary><Shift>s").as_deref(), Some("Ctrl+Shift+S"));
        assert_eq!(keys("<Alt>Page_Up").as_deref(), Some("Alt+Page Up"));
        assert_eq!(keys("F5").as_deref(), Some("F5"));
        assert_eq!(keys("<Primary>"), None);
        assert_eq!(keys(""), None);
    }
}
