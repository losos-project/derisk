//! How much of a menu there is room for. An app can send anything.

use derisk_bar::{Menu, MenuEntry};

/// The room that is left.
pub(crate) struct Room(usize);

impl Room {
    /// How many entries all menus of a window may have.
    pub(crate) const MOST: usize = 4096;
    /// How deep they may be in each other.
    pub(crate) const DEEPEST: usize = 8;
    /// The longest label, in letters.
    const LONGEST: usize = 256;

    /// `menus`, without what there is no room for.
    pub(crate) fn fit(menus: Vec<Menu>) -> Vec<Menu> {
        let mut room = Self(Self::MOST);
        let menus = menus.into_iter().map_while(|menu| {
            room.0 = room.0.checked_sub(1)?;
            Some(Menu {
                title: Self::cut(menu.title),
                entries: room.entries(menu.entries, 1),
            })
        });
        menus.collect()
    }

    /// `entries` of a menu `deep` in others.
    fn entries(&mut self, entries: Vec<MenuEntry>, deep: usize) -> Vec<MenuEntry> {
        let entries = entries.into_iter().map_while(|entry| {
            self.0 = self.0.checked_sub(1)?;
            Some(match entry {
                MenuEntry::Submenu { label, entries } => MenuEntry::Submenu {
                    label: Self::cut(label),
                    entries: if deep < Self::DEEPEST {
                        self.entries(entries, deep + 1)
                    } else {
                        Vec::new()
                    },
                },
                MenuEntry::Item {
                    id,
                    label,
                    shortcut,
                    enabled,
                    checked,
                } => MenuEntry::Item {
                    id,
                    label: Self::cut(label),
                    shortcut: shortcut.map(Self::cut),
                    enabled,
                    checked,
                },
                MenuEntry::Separator => entry,
            })
        });
        entries.collect()
    }

    fn cut(mut text: String) -> String {
        if let Some((end, _)) = text.char_indices().nth(Self::LONGEST) {
            text.truncate(end);
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn menu(entries: Vec<MenuEntry>) -> Menu {
        Menu {
            title: "File".into(),
            entries,
        }
    }

    #[test]
    fn a_menu_that_fits_stays_as_it_is() {
        let label = "More".to_owned();
        let entries = vec![MenuEntry::item("1", "New")];
        let more = MenuEntry::Submenu { label, entries };
        let menus = vec![menu(vec![more, MenuEntry::Separator])];
        assert_eq!(Room::fit(menus.clone()), menus);
    }

    #[test]
    fn what_is_too_much_is_left_out() {
        let many = vec![MenuEntry::item("1", "ž".repeat(1000)); Room::MOST];
        let fitted = Room::fit(vec![menu(many), menu(Vec::new())]);
        assert_eq!(fitted.len(), 1);
        assert_eq!(fitted[0].entries.len(), Room::MOST - 1);
        let short = MenuEntry::item("1", "ž".repeat(Room::LONGEST));
        assert_eq!(fitted[0].entries[0], short);

        let mut deep = Vec::new();
        for _ in 0..20 {
            let label = String::new();
            let entries = deep;
            deep = vec![MenuEntry::Submenu { label, entries }];
        }
        let mut entries = &Room::fit(vec![menu(deep)])[0].entries;
        let mut depth = 0;
        while let [MenuEntry::Submenu { entries: inner, .. }] = entries.as_slice() {
            entries = inner;
            depth += 1;
        }
        assert_eq!(depth, Room::DEEPEST);
    }
}
