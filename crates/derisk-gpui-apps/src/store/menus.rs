//! The Store's menus, the keys that do the same, and what they do.

use derisk_gpui_kit::{RightClick, RightClicked, frame::Frame, menus::Menus};
use derisk_store::Page;
use derisk_words::t;
use gpui::{Action, App, Context, Div, KeyBinding, actions, prelude::*};
use mcsapi_components_gpui::{Menu, MenuBar, MenuItem};

use super::{
    Store,
    actions::Deed,
    asking::{AskToo, ThroughTor},
};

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

/// Does something to an app.
#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = store, no_json)]
struct Do(Deed, String);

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
            MenuItem::action(t!("Back"), Back).disabled(model.history.is_empty()),
            MenuItem::action(t!("Refresh"), Refresh).disabled(!idle),
            MenuItem::separator(),
            MenuItem::action(t!("Update all"), UpdateAll)
                .disabled(!idle || model.updates.is_empty()),
            MenuItem::action(t!("Cancel"), Cancel).disabled(!model.stoppable),
        ];
        let app = self.app_items();
        let app = (!app.is_empty()).then(|| Menu::new(t!("App")).items(app));
        let search = self.search_items();
        let search = (!search.is_empty()).then(|| Menu::new(t!("Search")).items(search));
        let store = Menu::new(t!("Store")).items(self.sidebar.menu(store));
        MenuBar::new([store].into_iter().chain(app).chain(search))
    }

    /// What can be done to app `id`.
    fn items_of(&self, id: &str) -> Vec<MenuItem> {
        let idle = self.model.idle() && self.model.confirm.is_none();
        let deeds = self.deeds(id).into_iter();
        let items = deeds.map(|(label, deed)| MenuItem::action(label, Do(deed, id.to_owned())));
        items.map(|item| item.disabled(!idle)).collect()
    }

    /// What a right click offers: what can be done to the app under it, or
    /// else on the page.
    pub(super) fn pointed_items(&mut self) -> Vec<MenuItem> {
        if let Some(id) = self.pointed.take() {
            return self.items_of(&id);
        }
        let mut items = self.app_items();
        if !items.is_empty() {
            items.push(MenuItem::separator());
        }
        let page = [
            MenuItem::action(t!("Back"), Back).disabled(self.model.history.is_empty()),
            MenuItem::action(t!("Refresh"), Refresh).disabled(!self.model.idle()),
        ];
        items.into_iter().chain(page).collect()
    }

    /// What can be done to the app or package whose page is shown.
    fn app_items(&self) -> Vec<MenuItem> {
        match self.model.page.clone() {
            _ if self.model.searching() => Vec::new(),
            Page::App(id) => self.items_of(&id),
            Page::Package(path) => {
                let package = self
                    .model
                    .file_at(&path)
                    .and_then(|found| found.as_ref().ok());
                let take = package.map(|package| MenuItem::action(package.verb(), TakePackage));
                let taken = self.model.takes_package(&path);
                take.map(|item| item.disabled(!taken)).into_iter().collect()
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
            .on_action(cx.listener(|this, Do(deed, id): &Do, _, cx| {
                this.carry_out(*deed, id, cx);
            }))
            .on_action(cx.listener(|this, store: &AskToo, _, cx| this.ask_too(store, cx)))
            .on_action(cx.listener(|this, tor: &ThroughTor, _, cx| this.through_tor(tor, cx)))
    }
}

impl RightClicked for Store {
    fn right_click(&mut self) -> &mut RightClick {
        &mut self.right_click
    }

    fn right_click_items(&mut self, _: &App) -> Vec<MenuItem> {
        self.pointed_items()
    }
}
