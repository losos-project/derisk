//! The Store's menus, the keys that do the same, and what they do.

use derisk_gpui_kit::{frame::Frame, menus::Menus};
use derisk_store::Page;
use gpui::{Action, App, Context, Div, KeyBinding, Menu, MenuItem, actions, prelude::*};
use mcsapi_components_gpui::MenuBar;

use super::{Store, actions::Deed};

actions!(
    store,
    [
        /// Goes to the page before.
        Back,
        /// Reads the catalogues again and looks for updates.
        Refresh,
        /// Updates every app with an update waiting.
        UpdateAll,
        /// Calls off what is being done.
        Cancel,
        /// Hands over the package whose page is shown.
        TakePackage,
    ]
);

/// Does something to the app whose page is shown.
#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = store, no_json)]
struct Do(Deed);

impl Store {
    pub(super) fn bind_keys(cx: &mut App) {
        let context = Some("Store");
        let keys = [
            KeyBinding::new("alt-left", Back, context),
            KeyBinding::new("f5", Refresh, context),
        ];
        Menus::bind_keys(cx, keys);
    }

    pub(super) fn menus(&self) -> MenuBar {
        let model = &self.model;
        let idle = model.idle();
        let store = [
            MenuItem::action("Back", Back).disabled(model.history.is_empty()),
            MenuItem::action("Refresh", Refresh).disabled(!idle),
            MenuItem::separator(),
            MenuItem::action("Update all", UpdateAll).disabled(!idle || model.updates.is_empty()),
            MenuItem::action("Cancel", Cancel).disabled(!model.stoppable),
        ];
        let app = self.app_items(idle);
        let app = (!app.is_empty()).then(|| Menu::new("App").items(app));
        let store = Menu::new("Store").items(store);
        MenuBar::new([store].into_iter().chain(app))
    }

    /// What can be done to the app or package whose page is shown.
    fn app_items(&self, idle: bool) -> Vec<MenuItem> {
        match self.model.page.clone() {
            _ if self.model.searching() => Vec::new(),
            Page::App(id) => {
                let idle = idle && self.model.confirm.is_none();
                let deeds = self.deeds(&id).into_iter();
                let items = deeds.map(|(label, deed)| MenuItem::action(label, Do(deed)));
                items.map(|item| item.disabled(!idle)).collect()
            }
            Page::Package(path) => {
                let package = self
                    .model
                    .file_at(&path)
                    .and_then(|found| found.as_ref().ok());
                let take = package.map(|package| MenuItem::action(package.verb(), TakePackage));
                take.map(|item| item.disabled(!idle)).into_iter().collect()
            }
            _ => Vec::new(),
        }
    }

    /// The window's root, which does what the menus and their keys say.
    pub(super) fn root(&self, cx: &mut Context<Self>) -> Div {
        Frame::root(cx)
            .key_context("Store")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Back, _, cx| this.back(cx)))
            .on_action(cx.listener(|this, _: &Refresh, _, cx| {
                if this.model.idle() {
                    this.model.refresh();
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &UpdateAll, _, cx| {
                this.model.update(None);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &Cancel, _, cx| {
                this.model.cancel();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &TakePackage, _, cx| {
                if let Page::Package(path) = this.model.page.clone() {
                    this.model.take_package(&path);
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, Do(deed): &Do, _, cx| {
                if let Page::App(id) = this.model.page.clone() {
                    this.carry_out(*deed, &id, cx);
                }
            }))
    }
}
