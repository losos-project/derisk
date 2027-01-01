//! The pages down the left, grouped.

use derisk_settings::Page;
use derisk_words::Words;
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, StatefulInteractiveElement as _, Styled, div,
    px,
};
use mcsapi_components_gpui::{Measure, Tokens};

use super::SettingsWindow;
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    pub(super) fn sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
        let ink = Tokens::get(cx).foreground;
        let mut entries = Vec::new();
        for (title, pages) in Page::SECTIONS {
            let listed: Vec<Page> = pages
                .iter()
                .copied()
                .filter(|&page| self.app.listed(page))
                .collect();
            if listed.is_empty() {
                continue;
            }
            entries.push(
                div()
                    .flex_none()
                    .px(Measure::space(10.0))
                    .pt(Measure::space(10.0))
                    .pb(px(2.0))
                    .text_size(Measure::text(11.0))
                    .text_color(ink)
                    .child(Words::of(title))
                    .into_any_element(),
            );
            entries.extend(listed.into_iter().map(|page| {
                let icon = self.glyphs.entry(page.icon(), cx);
                let open = self.app.page == page;
                self.sidebar
                    .entry(cx, page.action(), icon, page.label(), open)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.app.page = page;
                        cx.notify();
                    }))
                    .into_any_element()
            }));
        }
        Frame::navigation(cx, self.phone, None, entries)
    }
}
