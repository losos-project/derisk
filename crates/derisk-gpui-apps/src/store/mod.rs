//! The Store as a GPUI view.
//!
//! The catalogue, the orders to flatpak and the threads that carry them out
//! come from `derisk-store`'s [`StoreModel`]; this draws them in the shared
//! frame.

mod about;
mod accordion;
mod actions;
mod app_page;
mod asking;
mod category;
mod details;
mod developer;
mod explore;
mod feed;
mod icons;
mod installed;
mod layout;
mod maker;
mod menus;
mod notes;
mod offers;
mod package;
mod permissions;
mod platform;
mod posts;
mod releases;
mod render;
mod reviews;
mod screens;
mod shell;
mod sidebar;
mod tiles;
mod trial;
mod under_way;

use derisk_words::t;
use std::{path::PathBuf, time::Duration};

use derisk_store::{Page, StoreModel};
use gpui::{AppContext as _, Context, Entity, FocusHandle, Subscription, Window};
use mcsapi_components_gpui::TextInput;

use derisk_gpui_kit::{RightClick, Sidebar, glyph::Glyphs, menus::Menus};
use icons::IconCache;

/// The Store window's root view.
pub struct Store {
    model: StoreModel,
    search: Entity<TextInput>,
    icons: IconCache,
    glyphs: Glyphs,
    /// Whether the open page shows the whole description.
    unfolded: bool,
    /// Which screenshot the open page shows.
    screen: usize,
    /// The keyboard, while it is not in the search.
    focus: FocusHandle,
    right_click: RightClick,
    sidebar: Sidebar,
    /// The categories and systems whose parts the sidebar shows.
    listed: Vec<Page>,
    /// The app that the right click under way is on.
    pointed: Option<String>,
    _subscriptions: [Subscription; 2],
}

impl Store {
    /// The store, opened on the package at `file` when there is one, or on
    /// the installed apps when `file` is the desktop action `installed`.
    pub fn new(file: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let installed = file
            .as_deref()
            .is_some_and(|file| file.as_os_str() == "installed");
        let mut model = match file {
            Some(file) if !installed => StoreModel::open_file(&file),
            _ => StoreModel::new(),
        };
        if installed {
            model.go(Page::Installed);
        }
        Self::on(model, window, cx)
    }

    /// The store with `model` behind it.
    pub fn on(model: StoreModel, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| TextInput::new(cx).placeholder(t!("Search")));
        let searched = cx.observe(&search, |this: &mut Self, input, cx| {
            input.read(cx).text().clone_into(&mut this.model.query);
            cx.notify();
        });
        Self::bind_keys(cx);
        let focus = cx.focus_handle();
        let sidebar = Sidebar::new(&focus, cx);
        let kept = Menus::keep_keyboard(focus.clone(), window, cx);
        window.set_window_title(t!("Store"));
        cx.spawn(async move |this, cx| {
            loop {
                let wait = this.update(cx, Self::take_in).unwrap_or(Duration::ZERO);
                if wait.is_zero() {
                    break;
                }
                cx.background_executor().timer(wait).await;
            }
        })
        .detach();
        Self {
            model,
            search,
            icons: IconCache::default(),
            glyphs: Glyphs::default(),
            unfolded: false,
            screen: 0,
            focus,
            right_click: RightClick::default(),
            sidebar,
            listed: Vec::new(),
            pointed: None,
            _subscriptions: [searched, kept],
        }
    }

    /// Takes in what the threads sent, and says how long to wait before
    /// looking again: soon while something is owed, now and then otherwise.
    fn take_in(&mut self, cx: &mut Context<Self>) -> Duration {
        let (any, icons) = self.model.receive();
        for (file, image) in icons {
            self.icons.insert(file, image);
        }
        if any || self.model.waiting() {
            cx.notify();
        }
        Duration::from_millis(if self.model.waiting() { 150 } else { 1000 })
    }

    /// Opens `page`, closing the search that was over it.
    fn go(&mut self, page: Page, cx: &mut Context<Self>) {
        self.model.go(page);
        self.turned(cx);
    }

    /// Goes back to the page before.
    fn back(&mut self, cx: &mut Context<Self>) {
        self.model.back();
        self.turned(cx);
    }

    /// What goes with the page that was left.
    fn turned(&mut self, cx: &mut Context<Self>) {
        self.unfolded = false;
        self.screen = 0;
        // What was done on the page before is no news of this one.
        if matches!(self.model.status, Some(Ok(_))) {
            self.model.status = None;
        }
        self.icons.forget_screenshots(cx);
        self.search.update(cx, |input, cx| input.set_text("", cx));
        cx.notify();
    }
}
