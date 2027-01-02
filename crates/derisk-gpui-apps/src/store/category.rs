//! A category or one of its sections, and what a search found.

use derisk_store::{Category, Platform, category};
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, Window};

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    pub(super) fn category(
        &mut self,
        category: Category,
        section: Option<&str>,
        phone: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (shown, body) = match self.model.catalog.clone() {
            None => (String::new(), self.pending(cx)),
            Some(catalog) => {
                let apps = catalog.in_category(category, section);
                let ids: Vec<String> = apps.map(|app| app.id().to_owned()).collect();
                let part = section.map_or_default(category::section_name);
                let list = Self::key(&["category", category.name(), section.unwrap_or_default()]);
                (
                    Frame::facts([part, Self::apps(ids.len())]),
                    Self::grid(list, ids, phone, window, cx),
                )
            }
        };
        self.shell(phone, category.name(), &shown, None, body, cx)
    }

    /// What the search field found, in place of the page.
    pub(super) fn results(
        &mut self,
        phone: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let words = self.model.query.trim().to_owned();
        let ids = self.model.found();
        let shown = match ids.len() {
            0 => String::new(),
            count => Self::apps(count),
        };
        let title = self.model.platform().map_or(t!("Search"), Platform::name);
        let body = if ids.is_empty() && self.model.catalog.is_none() {
            self.pending(cx)
        } else if ids.is_empty() && self.model.waits() {
            Self::busy(t!("Searching").to_owned())
        } else if ids.is_empty() && self.model.refused() {
            // The line above says who refused, and why.
            Self::scroller("refused").into_any_element()
        } else if ids.is_empty() {
            Self::message(cx, t!("No apps found"), String::new())
        } else {
            // By its words, so that a new search starts at the top.
            Self::grid(Self::key(&["results", &words]), ids, phone, window, cx)
        };
        let above = self.asking(cx);
        self.shell(phone, title, &shown, above, body, cx)
    }
}
