//! The pages: the front page and your apps, every category, then the other
//! systems.

use derisk_store::{Category, Page, Platform};
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, StatefulInteractiveElement as _};

use super::{Store, accordion::Part};
use derisk_gpui_kit::frame::Frame;

impl Store {
    pub(super) fn sidebar(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let installed = match self.model.updates.len() {
            0 => t!("Installed").to_owned(),
            n => t!("Installed (%{n} to update)", n),
        };
        let mut entries = vec![
            self.page_entry("starred", t!("Explore"), Page::Explore, cx),
            self.page_entry("applications-all", &installed, Page::Installed, cx),
        ];
        for category in Category::ALL {
            entries.extend(self.category_entries(category, cx));
        }
        if self.model.stores.shelves.is_some() {
            entries.push(Frame::nav_heading(cx, t!("Other systems")));
            for platform in Platform::ALL {
                entries.extend(self.platform_entries(platform, cx));
            }
        }
        Frame::navigation(cx, phone, Some(t!("Linux")), entries)
    }

    /// Before the catalogue is read every category is listed; after, only
    /// the ones with apps in it.
    fn category_entries(&self, category: Category, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (icon, name) = (category.icon(), category.name());
        let page = Page::Category(category, None);
        match self.model.catalog.as_deref() {
            Some(catalog) if catalog.count(category) == 0 => Vec::new(),
            Some(catalog) if !catalog.sections(category, Self::few()).is_empty() => {
                let parts = || Part::of_category(catalog, category);
                self.accordion(icon, name, page, parts, cx)
            }
            _ => vec![self.page_entry(icon, name, page, cx)],
        }
    }

    /// A system whose stores have no list has nothing to unfold.
    fn platform_entries(&self, platform: Platform, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (icon, name) = (platform.icon(), platform.name());
        let page = Page::Platform(platform, None);
        match self.model.stores.shelves.as_deref() {
            Some(shelves) if shelves.of(platform, None).next().is_some() => {
                let parts = || Part::of_platform(shelves, platform);
                self.accordion(icon, name, page, parts, cx)
            }
            _ => vec![self.page_entry(icon, name, page, cx)],
        }
    }

    fn page_entry(
        &self,
        icon: &str,
        label: &str,
        page: Page,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let on = self.shows(&page);
        let icon = self.glyphs.entry(icon, cx);
        self.sidebar
            .entry(cx, label.to_owned(), icon, label, on)
            .on_click(cx.listener(move |this, _, _, cx| this.go(page.clone(), cx)))
            .into_any_element()
    }
}
