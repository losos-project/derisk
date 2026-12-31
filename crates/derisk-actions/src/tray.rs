//! The system tray: the icons of apps that go on in the background.
//!
//! An icon is kept as its shape alone ([`Pixels::shape`]). What draws it gives
//! it a colour, so it follows the bar's when that changes.

pub use derisk_bar::{Pixels, TrayIcon};

/// Every tray item, in the order they came.
#[derive(Clone, Debug, Default)]
pub struct Tray {
    items: Vec<TrayIcon>,
    generation: u64,
}

impl Tray {
    /// Adds `item`, or replaces the one with its ID where that is.
    pub fn insert(&mut self, item: TrayIcon) {
        match self.items.iter_mut().find(|other| other.id == item.id) {
            Some(same) if *same == item => return,
            Some(other) => *other = item,
            None => self.items.push(item),
        }
        self.generation += 1;
    }

    /// Removes the item `id`.
    pub fn remove(&mut self, id: &str) {
        let before = self.items.len();
        self.items.retain(|item| item.id != id);
        if self.items.len() != before {
            self.generation += 1;
        }
    }

    /// The items, in order.
    pub fn items(&self) -> std::slice::Iter<'_, TrayIcon> {
        self.items.iter()
    }

    /// Grows whenever an item changes, so what draws them knows when to.
    #[must_use]
    pub fn generation(&self) -> u64 {
        self.generation
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, title: &str) -> TrayIcon {
        TrayIcon {
            id: id.into(),
            title: title.into(),
            ..TrayIcon::default()
        }
    }

    #[test]
    fn items_keep_their_places() {
        let mut tray = Tray::default();
        tray.insert(item(":1.9", "Chat"));
        tray.insert(item(":1.10", "Sync"));
        tray.insert(item(":1.9", "Chat, 2 unread"));
        let titles: Vec<_> = tray.items().map(|item| item.title.as_str()).collect();
        assert_eq!(titles, ["Chat, 2 unread", "Sync"]);
    }

    #[test]
    fn only_a_change_counts_as_one() {
        let mut tray = Tray::default();
        tray.insert(item(":1.9", "Chat"));
        let before = tray.generation();
        tray.insert(item(":1.9", "Chat"));
        tray.remove(":1.10");
        assert_eq!(tray.generation(), before);
        tray.remove(":1.9");
        assert_ne!(tray.generation(), before);
    }
}
