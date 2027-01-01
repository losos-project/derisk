//! The pages: the front page and your apps, every category, then the other
//! systems.

use derisk_store::{Category, Page, Platform};
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, StatefulInteractiveElement as _};

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    pub(super) fn sidebar(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let searching = self.model.searching();
        let installed = match self.model.updates.len() {
            0 => t!("Installed").to_owned(),
            n => t!("Installed (%{n} to update)", n),
        };
        let mut pages = vec![
            ("starred", t!("Explore").to_owned(), Page::Explore),
            ("applications-all", installed, Page::Installed),
        ];
        // Before the catalogue is read every category is listed; after,
        // only the ones with apps in it.
        pages.extend(
            Category::ALL
                .into_iter()
                .filter(|&c| {
                    self.model
                        .catalog
                        .as_ref()
                        .is_none_or(|catalog| catalog.count(c) > 0)
                })
                .map(|c| (c.icon(), c.name().to_owned(), Page::Category(c, None))),
        );
        let mut entries: Vec<AnyElement> = pages
            .into_iter()
            .map(|(icon, label, page)| self.page_entry(icon, &label, page, searching, cx))
            .collect();
        if self.model.stores.shelves.is_some() {
            // The tabs along the top of a phone have no room for a heading.
            if !phone {
                entries.push(Frame::nav_heading(cx, t!("Other systems")));
            }
            for platform in Platform::ALL {
                let page = Page::Platform(platform, None);
                entries.push(self.page_entry(
                    platform.icon(),
                    platform.name(),
                    page,
                    searching,
                    cx,
                ));
            }
        }
        Frame::navigation(cx, phone, Some(t!("Linux")), entries)
    }

    fn page_entry(
        &self,
        icon: &str,
        label: &str,
        page: Page,
        searching: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // A search on a system's page stays on it.
        let on = match (&self.model.page, &page) {
            (Page::Platform(a, _), Page::Platform(b, _)) => a == b,
            (Page::Category(a, _), Page::Category(b, _)) => a == b && !searching,
            (shown, page) => shown == page && !searching,
        };
        let icon = self.glyphs.entry(icon, cx);
        Frame::nav_entry(cx, label.to_owned(), icon, label, on)
            .on_click(cx.listener(move |this, _, _, cx| this.go(page.clone(), cx)))
            .into_any_element()
    }
}
