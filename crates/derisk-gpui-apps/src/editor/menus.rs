//! The Text Editor's menus, the keys that do the same, and what they do.

use derisk_editor::Pending;
use derisk_gpui_kit::{frame::Frame, menus::Menus};
use gpui::{App, Context, Div, KeyBinding, Menu, MenuItem, actions, prelude::*};
use mcsapi_components_gpui::MenuBar;

use super::Editor;

actions!(
    editor,
    [
        /// Starts an untitled document.
        New,
        /// Writes the document to the location.
        Save,
        /// Goes back to what the file holds.
        Revert,
        /// Shows and hides the fields to find and replace text.
        Find,
        /// Replaces what is found, everywhere.
        ReplaceAll,
    ]
);

impl Editor {
    pub(super) fn bind_keys(cx: &mut App) {
        let context = Some("Editor");
        let keys = [
            KeyBinding::new("ctrl-n", New, context),
            KeyBinding::new("ctrl-s", Save, context),
            KeyBinding::new("ctrl-f", Find, context),
        ];
        Menus::bind_keys(cx, keys);
    }

    /// Whether there is a file to go back to and something to give up.
    fn can_revert(&self) -> bool {
        self.app.document.is_dirty() && self.app.document.path().is_some()
    }

    pub(super) fn menus(&self, cx: &App) -> MenuBar {
        // A second New would answer the question of the first.
        let asking = self.app.confirm_discard.is_some();
        let file = [
            MenuItem::action("New", New).disabled(asking),
            MenuItem::separator(),
            MenuItem::action("Save", Save).disabled(!self.app.can_save()),
            MenuItem::action("Revert", Revert).disabled(asking || !self.can_revert()),
        ];
        let can_replace = self.app.show_find && !self.app.find.is_empty();
        let find = [
            MenuItem::separator(),
            MenuItem::action("Find and replace", Find).checked(self.app.show_find),
            MenuItem::action("Replace all", ReplaceAll).disabled(!can_replace),
        ];
        let edit = Menus::text_items(cx).into_iter().chain(find);
        MenuBar::new([Menu::new("File").items(file), Menu::new("Edit").items(edit)])
    }

    /// The window's root, which does what the menus and their keys say.
    pub(super) fn root(cx: &mut Context<Self>) -> Div {
        Frame::root(cx)
            .key_context("Editor")
            .on_action(cx.listener(|this, _: &New, _, cx| this.request(Pending::New, cx)))
            .on_action(cx.listener(|this, _: &Save, _, cx| this.save(cx)))
            .on_action(cx.listener(|this, _: &Revert, _, cx| {
                if this.can_revert() {
                    this.app.document.revert();
                    this.app.status = Some(format!("Reverted {}", this.app.document.name()));
                    this.sync(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Find, window, cx| this.toggle_find(window, cx)))
            .on_action(cx.listener(|this, _: &ReplaceAll, _, cx| this.replace_all(cx)))
    }
}
