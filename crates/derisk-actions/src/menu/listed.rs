//! Every menu there is for a window: its app's, and the shell's own.

use derisk_bar::{Menu, MenuEntry};
use derisk_words::{Words, t};

use super::{
    GlobalMenu,
    window::{WINDOW, window_menu},
};

impl GlobalMenu {
    /// Everything the bar shows for `window`: app menus then the Window
    /// menu. An app with a Window menu of its own, as every macOS app has,
    /// gets the shell's entries after its own in that menu rather than a
    /// second menu of the same name.
    pub fn bar(&self, window: Option<u64>) -> impl Iterator<Item = Menu> + '_ {
        self.with(window, window_menu)
    }

    /// [`GlobalMenu::bar`] for a screen with room for one window at a time,
    /// where there is nothing to tile, snap or maximize.
    pub fn narrow(&self, window: Option<u64>) -> impl Iterator<Item = Menu> + '_ {
        self.with(window, Self::narrow_menu)
    }

    /// The Window menu where windows take turns on the whole screen.
    fn narrow_menu() -> Menu {
        Menu {
            title: Words::of(WINDOW).into(),
            entries: vec![
                MenuEntry::item("derisk.minimize", t!("Minimize")),
                MenuEntry::item("derisk.close", t!("Close")),
            ],
        }
    }

    /// How many menus there are for `window`, the Window menu included.
    #[must_use]
    pub fn count(&self, window: u64) -> usize {
        let menus = self.app_menus(window);
        menus.len() + usize::from(!menus.iter().any(|m| m.title == WINDOW))
    }

    fn with(&self, window: Option<u64>, shells: fn() -> Menu) -> impl Iterator<Item = Menu> + '_ {
        window.into_iter().flat_map(move |w| {
            let menus = self.app_menus(w);
            let own = menus.iter().position(|m| m.title == WINDOW);
            menus
                .iter()
                .enumerate()
                .map(move |(i, m)| {
                    let mut m = m.clone();
                    if Some(i) == own {
                        m.entries.push(MenuEntry::Separator);
                        m.entries.extend(shells().entries);
                    }
                    m
                })
                .chain(own.is_none().then(shells))
        })
    }
}
