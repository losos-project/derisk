//! The process table.

use derisk_monitor::{SortKey, proc::format_kib};
use derisk_words::t;
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement as _, Styled, div, px,
};
use mcsapi_components_gpui::{ScrollArea, Tokens};

use super::{
    Monitor,
    columns::{Column, ProcessState},
};
use derisk_gpui_kit::frame::Frame;

impl Monitor {
    pub(super) fn sort_header(&self, cx: &mut Context<Self>, narrow: bool) -> AnyElement {
        let t = Tokens::get(cx);
        let mut row = div()
            .flex()
            .items_center()
            .px(px(2.0))
            .pb(px(6.0))
            .text_size(px(12.0))
            .text_color(t.muted_foreground);
        for column in Column::all() {
            let (name, key) = (column.label(), column.sort_key());
            if narrow && !column.on_phone() {
                continue;
            }
            let mark = match (key, self.app.sort) {
                (Some(key), sort) if key == sort => {
                    if matches!(sort, SortKey::Pid | SortKey::Name) {
                        "▲ "
                    } else {
                        "▼ "
                    }
                }
                _ => "",
            };
            let cell = column.apply(div().id(name)).child(format!("{mark}{name}"));
            row = row.child(match key {
                Some(key) => cell
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.app.sort = key;
                        cx.notify();
                    }))
                    .into_any_element(),
                None => cell.into_any_element(),
            });
        }
        row.into_any_element()
    }

    fn select(&mut self, pid: u32, cx: &mut Context<Self>) {
        self.app.selected = Some(pid);
        // What was asked of the one before is no news of it.
        self.app.status = None;
        cx.notify();
    }

    pub(super) fn table(&self, narrow: bool, cx: &mut Context<Self>) -> AnyElement {
        let rows = self.app.rows();
        if rows.is_empty() {
            return Frame::empty(cx, t!("No processes match"), t!("Try another name or PID."))
                .into_any_element();
        }
        let mut list = ScrollArea::down("processes").gap(px(2.0));
        for p in rows {
            let pid = p.pid;
            let selected = self.app.selected == Some(pid);
            let texts = [
                p.pid.to_string(),
                p.name.clone(),
                ProcessState(p.state).label().to_owned(),
                format!("{:.1}%", p.cpu),
                format_kib(p.rss),
                p.threads.to_string(),
            ];
            let mut row = Frame::list_row(cx, ("process", pid as usize), selected)
                .px(px(2.0))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, _, _, cx| this.select(pid, cx)),
                )
                .on_click(cx.listener(move |this, _, _, cx| this.select(pid, cx)));
            for (column, text) in Column::all().into_iter().zip(texts) {
                if narrow && !column.on_phone() {
                    continue;
                }
                row = row.child(column.apply(div()).child(text));
            }
            list = list.child(row);
        }
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(self.sort_header(cx, narrow))
            .child(list)
            .into_any_element()
    }
}
