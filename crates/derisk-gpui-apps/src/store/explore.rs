//! The front page: updates, news of your apps and what was just released.
//! The categories are beside it, so they are not here again.

use derisk_store::Catalog;
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement};

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    /// How many releases the feed shows, and how many of your apps' do.
    const FEED: usize = 40;
    const YOURS: usize = 6;

    pub(super) fn explore(&mut self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let body = match self.model.catalog.clone() {
            Some(catalog) => self.front(&catalog, cx),
            None => self.pending(cx),
        };
        self.shell(phone, t!("Explore"), "", None, body, cx)
    }

    fn front(&mut self, catalog: &Catalog, cx: &mut Context<Self>) -> AnyElement {
        let mut page = Self::scroller("explore");
        if !self.model.updates.is_empty() {
            page = page.child(self.updates_section(cx));
        }
        // Your apps' release notes come first: they are the news that is
        // about you.
        let yours: Vec<String> = self
            .model
            .feed
            .iter()
            .filter(|id| self.model.installed.contains_key(*id))
            .take(Self::YOURS)
            .cloned()
            .collect();
        if !yours.is_empty() {
            page = page.child(Frame::subheading(cx, t!("What's new in your apps")));
            for id in &yours {
                if let Some(app) = catalog.get(id) {
                    page = page.children(self.news(app, "yours", cx));
                }
            }
        }
        // An app whose news is above is not here again.
        let others = self.model.feed.iter().filter(|id| !yours.contains(id));
        let ids: Vec<String> = others.take(Self::FEED).cloned().collect();
        if !ids.is_empty() || yours.is_empty() {
            page = page.child(Frame::subheading(cx, t!("Just released")));
        }
        if ids.is_empty() && yours.is_empty() {
            page = page.child(t!("No app in the catalogue has release notes yet."));
        }
        for id in &ids {
            if let Some(app) = catalog.get(id) {
                page = page.children(self.news(app, "all", cx));
            }
        }
        page.into_any_element()
    }
}
