//! Settings' menu, the key that does the same, and what they do.

use derisk_gpui_kit::{frame::Frame, menus::Menus};
use gpui::{App, Context, Div, KeyBinding, Menu, MenuItem, actions, prelude::*};
use mcsapi_components_gpui::MenuBar;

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
        let dirty = self.app.is_dirty();
        MenuBar::new([Menu::new("File").items([
            MenuItem::action("Save", Save).disabled(!dirty),
            MenuItem::action("Revert", Revert).disabled(!dirty),
        ])])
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
