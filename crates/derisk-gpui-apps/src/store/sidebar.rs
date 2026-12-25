//! The pages: the front page and your apps, then every category.

use derisk_store::{Category, Page};
use gpui::{AnyElement, Context, IntoElement, StatefulInteractiveElement as _};

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    pub(super) fn sidebar(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let searching = self.model.searching();
        let installed = match self.model.updates.len() {
            0 => "Installed".to_owned(),
            n => format!("Installed ({n} to update)"),
        };
        let mut pages = vec![
            ("Explore".to_owned(), Page::Explore),
            (installed, Page::Installed),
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
                .map(|c| (c.name().to_owned(), Page::Category(c, None))),
        );
        let entries = pages
            .into_iter()
            .map(|(label, page)| {
                let on = !searching
                    && match (&self.model.page, &page) {
                        (Page::Category(a, _), Page::Category(b, _)) => a == b,
                        (shown, page) => shown == page,
                    };
                Frame::nav_entry(cx, label.clone(), &label, on)
                    .on_click(cx.listener(move |this, _, _, cx| this.go(page.clone(), cx)))
                    .into_any_element()
            })
            .collect();
        Frame::navigation(cx, phone, "Flathub", entries)
    }
}
