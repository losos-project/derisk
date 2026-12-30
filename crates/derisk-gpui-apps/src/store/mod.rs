//! The Store as a GPUI view.
//!
//! The catalogue, the orders to flatpak and the threads that carry them out
//! come from `derisk-store`'s [`StoreModel`]; this draws them in the shared
//! frame.

mod actions;
mod app_page;
mod asking;
mod bars;
mod category;
mod details;
mod explore;
mod feed;
mod icons;
mod installed;
mod layout;
mod notes;
mod offers;
mod permissions;
mod platform;
mod releases;
mod render;
mod reviews;
mod screens;
mod sidebar;
mod tiles;
mod trial;

use std::{collections::HashSet, path::PathBuf, time::Duration};

use derisk_store::{Page, StoreModel};
use gpui::{AppContext as _, Context, Entity, Subscription, Window};
use mcsapi_components_gpui::TextInput;

use derisk_gpui_kit::glyph::Glyphs;
use icons::IconCache;

/// The Store window's root view.
pub struct Store {
    model: StoreModel,
    search: Entity<TextInput>,
    icons: IconCache,
    glyphs: Glyphs,
    /// Apps whose earlier releases are unfolded.
    earlier: HashSet<String>,
    /// Which screenshot the open page shows.
    screen: usize,
    _search: Subscription,
}

impl Store {
    /// The store, opened on the `.flatpakref` or `.flatpakrepo` at `file`
    /// when there is one, or on the installed apps when `file` is the
    /// desktop action `installed`.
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
        let search = cx.new(|cx| TextInput::new(cx).placeholder("Search"));
        let subscription = cx.observe(&search, |this: &mut Self, input, cx| {
            input.read(cx).text().clone_into(&mut this.model.query);
            cx.notify();
        });
        window.set_window_title("Store");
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
            earlier: HashSet::new(),
            screen: 0,
            _search: subscription,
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
        self.screen = 0;
        self.icons.forget_screenshots(cx);
        self.search.update(cx, |input, cx| input.set_text("", cx));
        cx.notify();
    }
}
