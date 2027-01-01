//! The sortable listing of the open folder.

use derisk_files::{Entry, Kind, SortKey, fs_ops};
use derisk_words::t;
use gpui::{
    AnyElement, ClickEvent, Context, Hsla, InteractiveElement as _, IntoElement, MouseButton,
    MouseDownEvent, ParentElement, StatefulInteractiveElement as _, Styled, div, px,
};
use mcsapi_components_gpui::{ScrollArea, Tokens};

use super::Files;
use derisk_gpui_kit::frame::Frame;

impl Files {
    pub(super) fn listing(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let Some(browser) = &self.app.browser else {
            return Frame::empty(cx, t!("No folder open"), t!("Choose a place on the left."))
                .into_any_element();
        };
        // Each folder keeps its own place.
        let mut list =
            ScrollArea::down(format!("listing {}", browser.cwd().display())).gap(px(2.0));
        for (index, entry) in browser.visible().enumerate() {
            let selected = browser.is_selected(&entry.path);
            list = list.child(self.entry_row(entry, index, selected, phone, cx));
        }
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, click: &MouseDownEvent, window, cx| {
                    this.open_right_click(None, click.position, window, cx);
                }),
            )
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
            .gap(px(8.0))
            .px(px(10.0))
            .pb(px(6.0))
            .text_size(px(12.0))
            .text_color(t.muted_foreground);
        for (label, column) in [
            (t!("Name"), SortKey::Name),
            (t!("Size"), SortKey::Size),
            (t!("Modified"), SortKey::Modified),
        ] {
            if phone && column == SortKey::Size {
                continue;
            }
            let mark = if key == column { arrow } else { "" };
            let cell = div()
                .id(label)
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
                SortKey::Size => cell.px(px(4.0)).w(px(80.0)).flex_none().into_any_element(),
                SortKey::Modified => cell.px(px(4.0)).w(px(136.0)).flex_none().into_any_element(),
            });
        }
        header
    }

    /// The theme's picture for a file's type. Folders and links have a
    /// symbolic icon in `ink`, as has a file no theme has a picture for.
    fn entry_icon(&self, entry: &Entry, ink: Hsla) -> AnyElement {
        let symbol = |name| self.glyphs.show(name, 16.0, ink);
        if entry.kind == Kind::Directory {
            return symbol("folder");
        }
        if entry.symlink {
            return symbol("insert-link");
        }
        self.types
            .icons(&entry.name)
            .find_map(|icon| self.glyphs.picture(&icon, 16.0))
            .unwrap_or_else(|| symbol("text-x-generic"))
    }

    /// One entry: icon and name, size and modified time; a click selects
    /// it and a double click opens it.
    fn entry_row(
        &self,
        entry: &Entry,
        index: usize,
        selected: bool,
        phone: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let t = Tokens::get(cx);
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
        let clicked = path.clone();
        let cell = |text: String| {
            div()
                .px(px(4.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(text)
        };
        let mut row = Frame::nav_item(cx, ("entry", index), selected)
            .text_color(ink)
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, click: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    this.open_right_click(Some(&clicked), click.position, window, cx);
                }),
            )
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
                    .gap(px(4.0))
                    .child(self.entry_icon(entry, ink))
                    .child(cell(entry.name.clone())),
            );
        if !phone {
            row = row.child(cell(size).w(px(80.0)).flex_none());
        }
        row.child(cell(modified).w(px(136.0)).flex_none())
    }
}
