//! Settings' menu, the key that does the same, and what they do.

use derisk_gpui_kit::{RightClick, RightClicked, frame::Frame, menus::Menus};
use derisk_words::t;
use gpui::{App, Context, Div, KeyBinding, actions, prelude::*};
use mcsapi_components_gpui::{Menu, MenuBar, MenuItem};

use super::SettingsWindow;

actions!(
    settings,
    [
        /// Saves what was changed.
        Save,
        /// Goes back to the settings as they were saved.
        Revert,
    ]
);

impl SettingsWindow {
    pub(super) fn bind_keys(cx: &mut App) {
        let save = KeyBinding::new("ctrl-s", Save, Some("Settings"));
        Menus::bind_keys(cx, [save]);
    }

    pub(super) fn menus(&self) -> MenuBar {
        let items = self.sidebar.menu(self.items());
        MenuBar::new([Menu::new(t!("Edit")).items(items)])
    }

    fn items(&self) -> [MenuItem; 2] {
        let dirty = self.app.is_dirty();
        [
            MenuItem::action(t!("Save"), Save).disabled(!dirty),
            MenuItem::action(t!("Revert"), Revert).disabled(!dirty),
        ]
    }

    /// The window's root, which does what the menu and its key say.
    pub(super) fn root(&self, cx: &mut Context<Self>) -> Div {
        Frame::root(cx)
            .key_context("Settings")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Save, _, cx| this.save(cx)))
            .on_action(cx.listener(|this, _: &Revert, _, cx| this.revert(cx)))
    }

    pub(super) fn save(&mut self, cx: &mut Context<Self>) {
        if self.app.is_dirty() {
            self.app.save();
            self.show_error(cx);
            cx.notify();
        }
    }

    pub(super) fn revert(&mut self, cx: &mut Context<Self>) {
        self.app.revert();
        self.fields.clear();
        cx.notify();
    }
}

impl RightClicked for SettingsWindow {
    fn right_click(&mut self) -> &mut RightClick {
        &mut self.right_click
    }

    fn right_click_items(&mut self, _: &App) -> Vec<MenuItem> {
        self.items().into()
    }
}
