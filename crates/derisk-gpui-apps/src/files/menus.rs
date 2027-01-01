//! Files' menus, the keys that do the same, and what they do.

use derisk_words::t;
use std::iter::once;

use derisk_files::{Browser, ClipboardOp};
use gpui::{App, Context, Div, KeyBinding, Window, prelude::*};
use mcsapi_components_gpui::{Menu, MenuBar, MenuItem};

use super::{
    Files,
    menu_items::{
        Back, Copy, Cut, HiddenFiles, Items, NewFile, NewFolder, OpenWith, Paste, Rename, Trash,
    },
};

impl Files {
    /// Binds the keys of the menus, once for all windows.
    pub(super) fn bind_keys(cx: &mut App) {
        let bound = cx.key_bindings();
        if bound
            .borrow()
            .bindings_for_action(&NewFolder)
            .next()
            .is_some()
        {
            return;
        }
        let context = Some("Files");
        cx.bind_keys([
            KeyBinding::new("alt-left", Back, context),
            KeyBinding::new("ctrl-shift-n", NewFolder, context),
            KeyBinding::new("f2", Rename, context),
            KeyBinding::new("delete", Trash, context),
            KeyBinding::new("ctrl-x", Cut, context),
            KeyBinding::new("ctrl-c", Copy, context),
            KeyBinding::new("ctrl-v", Paste, context),
            KeyBinding::new("ctrl-h", HiddenFiles, context),
        ]);
    }

    /// The menus as they are now, for the top bar.
    pub(super) fn menus(&self) -> MenuBar {
        let items = Items::of(self);
        let view = Menu::new(t!("View")).items([items.back(), items.hidden()]);
        if self.picker.is_some() {
            let file = self.sidebar.menu([items.folder()]);
            return MenuBar::new([Menu::new(t!("File")).items(file), view]);
        }
        let line = || once(MenuItem::separator());
        let file = items.create().into_iter().chain(line());
        let file = file.chain(items.change()).chain(line());
        let file = file.chain(once(items.trash()));
        MenuBar::new([
            Menu::new(t!("File")).items(self.sidebar.menu(file)),
            Menu::new(t!("Edit")).items(items.take().into_iter().chain(once(items.paste()))),
            view,
        ])
    }

    /// Has `root` do what the menus and their keys say.
    pub(super) fn with_actions(&self, root: Div, cx: &mut Context<Self>) -> Div {
        let root = root.key_context("Files").track_focus(&self.focus);
        if self.is_asking() {
            return root;
        }
        let root = root
            .on_action(cx.listener(|this, _: &NewFolder, window, cx| {
                this.action("folder", window, cx);
            }))
            .on_action(cx.listener(|this, _: &Back, _, cx| {
                this.app.go(Browser::go_back);
                this.sync(cx);
            }))
            .on_action(cx.listener(|this, _: &HiddenFiles, _, cx| {
                if let Some(browser) = &mut this.app.browser {
                    browser.show_hidden = !browser.show_hidden;
                }
                cx.notify();
            }));
        if self.picker.is_some() {
            return root;
        }
        root.on_action(cx.listener(|this, _: &NewFile, window, cx| this.action("file", window, cx)))
            .on_action(cx.listener(|this, _: &OpenWith, _, cx| this.ask_for_app(cx)))
            .on_action(
                cx.listener(|this, _: &Rename, window, cx| this.action("rename", window, cx)),
            )
            .on_action(cx.listener(|this, _: &Trash, window, cx| this.action("trash", window, cx)))
            .on_action(cx.listener(|this, _: &Cut, _, cx| this.take(ClipboardOp::Cut, cx)))
            .on_action(cx.listener(|this, _: &Copy, _, cx| this.take(ClipboardOp::Copy, cx)))
            .on_action(cx.listener(|this, _: &Paste, window, cx| this.action("paste", window, cx)))
    }

    /// Gives the keyboard back to the listing once a dialog is gone.
    pub(super) fn take_keyboard_back(&self, window: &mut Window, cx: &mut Context<Self>) {
        let lost = window.focused(cx).is_none() || self.is_prompt_focused(window, cx);
        if lost && !self.is_asking() {
            window.focus(&self.focus, cx);
        }
    }

    /// Whether a dialog is open.
    pub(super) fn is_asking(&self) -> bool {
        let picking = self.app.picking.as_ref();
        let replacing = picking.is_some_and(|picking| picking.replacing.is_some());
        replacing || self.app.prompt.is_some() || self.app.open_with.is_some()
    }

    fn take(&mut self, how: ClipboardOp, cx: &mut Context<Self>) {
        if let Some(browser) = &mut self.app.browser
            && !browser.selection().is_empty()
        {
            browser.set_clipboard(how);
        }
        cx.notify();
    }
}
