//! The menus apps have on the session bus.

use std::sync::mpsc::Sender;

use derisk_app_menus::{Menued, Order};
use derisk_bar::{Menu, MenuEntry};

use crate::Session;

impl Menued for Session {
    fn app_menus_changed(&mut self, window: u64, menus: Vec<Menu>) {
        self.shell.menus.register_bus(window, menus);
        self.redraw = true;
    }
}

impl Session {
    /// Passes on what happened to a window, if its menus are followed.
    pub(super) fn tell_app_menus(&self, order: Order) {
        if let Some(host) = &self.app_menus {
            host.tell(order);
        }
    }

    /// The menu `title` of `window` is about to show. `ready` hears once its
    /// app has filled it in.
    pub(super) fn menu_opens(&self, window: u64, title: String, ready: Sender<()>) {
        self.tell_app_menus(Order::Show {
            window,
            title,
            ready,
        });
    }

    /// What is in the menu `title` of `window`, as the bar shows it.
    pub(super) fn menu_entries(&self, window: u64, title: &str) -> Option<Vec<MenuEntry>> {
        let mut menus = self.shell.menus.bar(Some(window));
        let menu = menus.find(|menu| menu.title == title)?;
        Some(menu.entries)
    }
}
