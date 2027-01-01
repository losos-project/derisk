//! Finding the item of an app's menus that goes back.

use derisk_bar::MenuEntry;

use super::GlobalMenu;

impl GlobalMenu {
    /// The item that goes back in `window`'s app, and whether there is
    /// anywhere to go back to now: the one with the shortcut that file
    /// managers and browsers have for it.
    #[must_use]
    pub fn back(&self, window: u64) -> Option<(String, bool)> {
        let mut menus = self.app_menus(window).iter();
        menus.find_map(|menu| Self::back_in(&menu.entries))
    }

    /// Whether `window`'s own app sent its menus over Wayland, as derisk's do,
    /// which list all that it does.
    #[must_use]
    pub fn says_all(&self, window: u64) -> bool {
        self.apps.contains(&window)
    }

    fn back_in(entries: &[MenuEntry]) -> Option<(String, bool)> {
        entries.iter().find_map(|entry| match entry {
            MenuEntry::Item {
                id,
                shortcut: Some(keys),
                enabled,
                ..
            } if Self::goes_back(keys) => Some((id.clone(), *enabled)),
            MenuEntry::Submenu { entries, .. } => Self::back_in(entries),
            _ => None,
        })
    }

    fn goes_back(keys: &str) -> bool {
        ["alt+left", "alt+←"].contains(&keys.to_lowercase().as_str())
    }
}
