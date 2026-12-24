//! The front page: updates, news of your apps, the categories and what was
//! just released.

use derisk_store::{Catalog, Category};
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div, px};

use super::Store;
use crate::frame::Frame;

impl Store {
    /// How many releases the feed shows, and how many of your apps' do.
    const FEED: usize = 40;
    const YOURS: usize = 6;

    pub(super) fn explore(
        &mut self,
        phone: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let description = match self.model.machine() {
            Some(machine) => {
                format!(
                    "Apps install into the {machine} machine and open on your desktop from there."
                )
            }
            None => "Apps from Flathub, and what is new in them.".to_owned(),
        };
        let body = match self.model.catalog.clone() {
            Some(catalog) => self.front(&catalog, phone, window, cx),
            None => self.pending(cx),
        };
        self.shell(phone, "Explore", &description, None, body, cx)
    }

    fn front(
        &mut self,
        catalog: &Catalog,
        phone: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut page = Self::scroller("explore");
        if !self.model.updates.is_empty() {
            page = page.child(self.updates_section(catalog, cx));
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
            page = page.child(Frame::subheading(cx, "What's new in your apps"));
            for id in &yours {
                if let Some(app) = catalog.get(id) {
                    page = page.children(self.news(app, "yours", cx));
                }
            }
        }
        page = page
            .child(Frame::subheading(cx, "Categories"))
            .child(self.category_tiles(catalog, phone, window, cx))
            .child(Frame::subheading(cx, "Just released on Flathub"))
            .child(Frame::note(
                cx,
                "The newest releases of Flathub's apps, with what their developers say changed.",
            ));
        let ids: Vec<String> = self.model.feed.iter().take(Self::FEED).cloned().collect();
        if ids.is_empty() {
            page = page.child("No app in the catalogue has release notes yet.");
        }
        for id in &ids {
            if let Some(app) = catalog.get(id) {
                page = page.children(self.news(app, "all", cx));
            }
        }
        page.into_any_element()
    }

    /// The category tiles, as many to a row as fit.
    fn category_tiles(
        &self,
        catalog: &Catalog,
        phone: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (columns, width) = Self::columns(window, phone, 200.0, 5);
        let listed: Vec<Category> = Category::ALL
            .into_iter()
            .filter(|&category| catalog.count(category) > 0)
            .collect();
        let rows = listed.chunks(columns).map(|row| {
            let tiles: Vec<AnyElement> = row
                .iter()
                .map(|&category| self.category_tile(category, catalog.count(category), width, cx))
                .collect();
            div().flex().gap(px(Self::GAP)).children(tiles)
        });
        div()
            .flex()
            .flex_col()
            .gap(px(Self::GAP))
            .children(rows.collect::<Vec<_>>())
            .into_any_element()
    }
}
