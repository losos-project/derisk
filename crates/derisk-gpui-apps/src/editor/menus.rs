//! The Text Editor's menus, the keys that do the same, and what they do.

use derisk_editor::{Asking, Pending};
use derisk_gpui_kit::{AddressBox, RightClick, RightClicked, frame::Frame, menus::Menus};
use derisk_words::t;
use gpui::{App, Context, Div, KeyBinding, Window, actions, prelude::*};
use mcsapi_components_gpui::{Menu, MenuBar, MenuItem};

use super::Editor;

actions!(
    editor,
    [
        /// Starts an untitled document.
        New,
        /// Goes to the box, for the path of a file to open.
        Open,
        /// Writes the document to its file.
        Save,
        /// Asks for another file to write the document to.
        SaveAs,
        /// Goes back to what the file holds.
        Revert,
        /// Goes to the box, for what to find in the text.
        Find,
        /// Asks what to put in place of what.
        Replace,
    ]
);

impl Editor {
    pub(super) fn bind_keys(cx: &mut App) {
        let context = Some("Editor");
        let keys = [
            KeyBinding::new("ctrl-n", New, context),
            KeyBinding::new("ctrl-o", Open, context),
            KeyBinding::new("ctrl-s", Save, context),
            KeyBinding::new("ctrl-shift-s", SaveAs, context),
            KeyBinding::new("ctrl-f", Find, context),
            KeyBinding::new("ctrl-h", Replace, context),
        ];
        Menus::bind_keys(cx, keys);
    }

    /// Whether there is a file to go back to and something to give up.
    fn can_revert(&self) -> bool {
        self.app.document.is_dirty() && self.app.document.path().is_some()
    }

    /// Whether no dialog is open.
    const fn is_idle(&self) -> bool {
        self.app.confirm_discard.is_none() && self.app.asking.is_none()
    }

    pub(super) fn menus(&self, cx: &App) -> MenuBar {
        let busy = !self.is_idle();
        let file = [
            MenuItem::action(t!("New"), New).disabled(busy),
            MenuItem::action(t!("Open"), Open).disabled(busy),
            MenuItem::separator(),
            MenuItem::action(t!("Save"), Save).disabled(busy || !self.app.can_save()),
            MenuItem::action(t!("Save as"), SaveAs).disabled(busy),
            MenuItem::action(t!("Revert"), Revert).disabled(busy || !self.can_revert()),
        ];
        let edit = Menu::new(t!("Edit")).items(self.text_items(cx));
        MenuBar::new([Menu::new(t!("File")).items(file), edit])
    }

    /// What can be done with the text, from the menu and a right click.
    pub(super) fn text_items(&self, cx: &App) -> Vec<MenuItem> {
        let busy = !self.is_idle();
        let mut items = Menus::text_items(cx);
        items.extend([
            MenuItem::separator(),
            MenuItem::action(t!("Find"), Find).disabled(busy),
            MenuItem::action(t!("Replace"), Replace).disabled(busy),
        ]);
        items
    }

    /// The window's root, which does what the menus and their keys say.
    pub(super) fn root(&self, cx: &mut Context<Self>) -> Div {
        let root = Frame::root(cx).key_context("Editor");
        if !self.is_idle() {
            return root;
        }
        root.on_action(cx.listener(|this, _: &New, _, cx| this.request(Pending::New, cx)))
            .on_action(cx.listener(|this, _: &Open, window, cx| {
                this.app.stop_finding();
                this.enter_box(window, cx);
            }))
            .on_action(cx.listener(|this, _: &Save, window, cx| {
                this.app.save();
                this.sync(cx);
                this.type_in_dialog(window, cx);
            }))
            .on_action(cx.listener(|this, _: &SaveAs, window, cx| {
                this.ask(Asking::Target, window, cx);
            }))
            .on_action(cx.listener(|this, _: &Revert, _, cx| {
                if this.can_revert() {
                    this.app.document.revert();
                    this.app.status = Some(t!("Reverted %{name}", name = this.app.document.name()));
                    this.sync(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Find, window, cx| this.enter_box(window, cx)))
            .on_action(cx.listener(|this, _: &Replace, window, cx| {
                this.ask(Asking::Replacement, window, cx);
            }))
    }

    pub(super) fn request(&mut self, pending: Pending, cx: &mut Context<Self>) {
        self.app.request(pending);
        self.sync(cx);
    }

    fn enter_box(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sync(cx);
        AddressBox::enter(&self.location, window, cx);
    }
}

impl RightClicked for Editor {
    fn right_click(&mut self) -> &mut RightClick {
        &mut self.right_click
    }

    fn right_click_items(&mut self, cx: &App) -> Vec<MenuItem> {
        self.text_items(cx)
    }
}
