//! Another system's apps, from the stores that list theirs.

use derisk_store::{Category, Platform};
use derisk_words::t;
use gpui::{AnyElement, Context, Window};

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    pub(super) fn platform(
        &mut self,
        platform: Platform,
        category: Option<Category>,
        phone: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let shelves = self.model.stores.shelves.clone().unwrap_or_default();
        let entries = shelves.of(platform, category);
        let ids: Vec<String> = entries.map(|entry| entry.first().id().to_owned()).collect();
        let shown = category.map_or("", Category::name);
        let (count, body) = if ids.is_empty() {
            let why = if platform.is_listed() {
                t!("Its lists are not here yet.")
            } else {
                t!("The App Store has no list, only a search.")
            };
            let body = Self::message(cx, why, String::new());
            (String::new(), body)
        } else {
            let list = Self::key(&["platform", platform.name(), shown]);
            let count = Frame::facts([shown.to_owned(), Self::apps(ids.len())]);
            (count, Self::grid(list, ids, phone, window, cx))
        };
        let above = self.asking(cx);
        self.shell(phone, platform.name(), &count, above, body, cx)
    }
}
