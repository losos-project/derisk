//! The menu of a right click on an entry, or beside them.

use std::path::Path;

use derisk_gpui_kit::{RightClick, RightClicked};
use gpui::{Context, Pixels, Point, Window};
use mcsapi_components_gpui::MenuItem;

use super::{Files, menu_items::Items};

impl Files {
    /// Opens the menu for `entry`, which the click selects unless it is
    /// selected already, or for the folder without one.
    pub(super) fn open_right_click(
        &mut self,
        entry: Option<&Path>,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(browser) = &mut self.app.browser else {
            return;
        };
        match entry {
            Some(path) if browser.is_selected(path) => {}
            Some(path) => self.app.press(path, false),
            None => browser.clear_selection(),
        }
        let items = self.clicked_items(entry.is_some());
        let home = self.focus.clone();
        self.right_click = RightClick::open(home, items, position, window, cx);
    }

    fn clicked_items(&self, on_entry: bool) -> Vec<MenuItem> {
        let items = Items::of(self);
        if self.picker.is_some() {
            return vec![items.folder(), MenuItem::separator(), items.hidden()];
        }
        let mut shown = Vec::new();
        if on_entry {
            shown.extend(items.change());
            shown.push(MenuItem::separator());
            shown.extend(items.take());
            shown.push(items.paste());
            shown.push(MenuItem::separator());
            shown.push(items.trash());
        } else {
            shown.extend(items.create());
            shown.push(MenuItem::separator());
            shown.push(items.paste());
            shown.push(MenuItem::separator());
            shown.push(items.hidden());
        }
        shown
    }
}

impl RightClicked for Files {
    fn right_click(&mut self) -> &mut RightClick {
        &mut self.right_click
    }
}
