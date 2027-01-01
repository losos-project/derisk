//! The sortable listing of the open folder.

use derisk_files::{Entry, Kind, SortKey, fs_ops};
use derisk_icons::FileKind;
use derisk_words::t;
use gpui::{
    AnyElement, ClickEvent, Context, InteractiveElement as _, IntoElement, MouseButton,
    MouseDownEvent, ParentElement, StatefulInteractiveElement as _, Styled, div, px,
};
use mcsapi_components_gpui::{Measure, ScrollArea, Tokens};

use super::Files;
use derisk_gpui_kit::frame::Frame;

impl Files {
    pub(super) fn listing(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let Some(browser) = &self.app.browser else {
            return Frame::empty(cx, t!("No folder open"), "").into_any_element();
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
            .gap(Measure::space(8.0))
            .px(Measure::space(10.0))
            .pb(Measure::space(6.0))
            .text_size(Measure::text(12.0))
            .text_color(t.foreground);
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
                SortKey::Size => cell
                    .px(Measure::space(4.0))
                    .w(px(80.0))
                    .flex_none()
                    .into_any_element(),
                SortKey::Modified => cell
                    .px(Measure::space(4.0))
                    .w(px(136.0))
                    .flex_none()
                    .into_any_element(),
            });
        }
        header
    }

    /// What tells the icon of `entry`.
    fn kind(entry: &Entry) -> FileKind<'_> {
        match entry.kind {
            Kind::Directory => FileKind::Folder,
            _ if entry.symlink => FileKind::Link,
            _ => FileKind::Named(&entry.name),
        }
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
        let picking = self.app.picking.as_ref();
        let can_pick = picking.is_none_or(|picking| picking.takes(entry));
        let ink = if can_pick {
            t.foreground
        } else {
            t.muted_foreground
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
                .px(Measure::space(4.0))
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
                    this.open(&path, cx);
                } else {
                    let modifiers = event.modifiers();
                    let extend = modifiers.control || modifiers.shift;
                    this.app.press(&path, extend);
                }
                this.sync(cx);
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(Measure::space(4.0))
                    .child(self.glyphs.file(Self::kind(entry), 16.0, ink))
                    .child(cell(entry.name.clone())),
            );
        if !phone {
            row = row.child(cell(size).w(px(80.0)).flex_none());
        }
        row.child(cell(modified).w(px(136.0)).flex_none())
    }
}
