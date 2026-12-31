//! The sidebar of places and the sortable listing of the open folder.

use derisk_files::{Entry, Kind, SortKey, fs_ops};
use gpui::{
    AnyElement, ClickEvent, Context, InteractiveElement as _, IntoElement, ParentElement,
    StatefulInteractiveElement as _, Styled, div, px,
};
use mcsapi_components_gpui::{
    ScrollArea, Tokens,
    ui::{Icon, IconName, IconSize},
};

use super::Files;
use derisk_gpui_kit::frame::Frame;

impl Files {
    pub(super) fn sidebar(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let cwd = self.app.browser.as_ref().map(|b| b.cwd().to_owned());
        let mut entries = Vec::new();
        for (index, (_, label, path)) in self.app.places().enumerate() {
            let open = cwd.as_ref() == Some(&path);
            let target = path.clone();
            entries.push(
                Frame::nav_entry(cx, ("place", index), label, open)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.app.open_place(&target);
                        this.sync(cx);
                    }))
                    .into_any_element(),
            );
        }
        entries.extend(self.drives(phone, cx));
        entries.extend(self.systems(phone, cx));
        Frame::navigation(cx, phone, "Places", entries).into_any_element()
    }

    pub(super) fn listing(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let Some(browser) = &self.app.browser else {
            return Frame::empty(cx, "No folder open", "Choose a place on the left.")
                .into_any_element();
        };
        // Each folder keeps its own place.
        let mut list = ScrollArea::down(format!("listing {}", browser.cwd().display()));
        for (index, entry) in browser.visible().enumerate() {
            let selected = browser.is_selected(&entry.path);
            list = list.child(Self::entry_row(entry, index, selected, phone, cx));
        }
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(Self::sort_header(browser.sort(), phone, cx))
            .child(list)
            .into_any_element()
    }

    /// The column headers, the sorted one marked, a click sorting by it.
    fn sort_header(
        (key, descending): (SortKey, bool),
        phone: bool,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let t = Tokens::get(cx);
        let arrow = if descending { "▲ " } else { "▼ " };
        let mut header = div()
            .flex()
            .items_center()
            .h(px(34.0))
            .px(px(8.0))
            .border_b_1()
            .border_color(t.border)
            .text_size(px(13.0))
            .font_weight(gpui::FontWeight::MEDIUM);
        for (label, column) in [
            ("Name", SortKey::Name),
            ("Size", SortKey::Size),
            ("Modified", SortKey::Modified),
        ] {
            if phone && column == SortKey::Size {
                continue;
            }
            let mark = if key == column { arrow } else { "" };
            let cell = div()
                .id(label)
                .px(px(4.0))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(browser) = &mut this.app.browser {
                        browser.sort_by(column);
                    }
                    cx.notify();
                }))
                .child(format!("{mark}{label}"));
            header = header.child(match column {
                SortKey::Name => cell.flex_1().min_w_0().into_any_element(),
                SortKey::Size => cell.w(px(80.0)).flex_none().into_any_element(),
                SortKey::Modified => cell.w(px(136.0)).flex_none().into_any_element(),
            });
        }
        header
    }

    /// One entry: icon and name, size and modified time; a click selects
    /// it and a double click opens it.
    fn entry_row(
        entry: &Entry,
        index: usize,
        selected: bool,
        phone: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let t = Tokens::get(cx);
        let icon = match (entry.kind, entry.symlink) {
            (Kind::Directory, _) => IconName::Folder,
            (_, true) => IconName::Link,
            _ => IconName::File,
        };
        let ink = if entry.is_hidden() {
            t.muted_foreground
        } else {
            t.foreground
        };
        let size = match entry.kind {
            Kind::Directory => "—".to_owned(),
            _ => fs_ops::human_size(entry.size),
        };
        let modified = entry.modified.map_or_else(
            || "—".to_owned(),
            |t| fs_ops::timestamp(t)[..16].replace('T', " "),
        );
        let path = entry.path.clone();
        let cell = |text: String| {
            div()
                .px(px(4.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(text)
        };
        let mut row = Frame::list_row(cx, ("entry", index), selected)
            .px(px(8.0))
            .text_color(ink)
            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                if event.click_count() >= 2 {
                    this.app.activate(&path);
                } else if let Some(browser) = &mut this.app.browser {
                    let modifiers = event.modifiers();
                    browser.select(&path, modifiers.control || modifiers.shift);
                }
                this.sync(cx);
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(Icon::new(icon).size(IconSize::Small))
                    .child(cell(entry.name.clone())),
            );
        if !phone {
            row = row.child(cell(size).w(px(80.0)).flex_none());
        }
        row.child(cell(modified).w(px(136.0)).flex_none())
    }
}
