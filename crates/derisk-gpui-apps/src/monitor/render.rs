//! Drawing the monitor: pages beside the sidebar, under its menus.

use derisk_monitor::View;
use derisk_words::t;
use gpui::{
    Context, IntoElement, ParentElement, Render, StatefulInteractiveElement as _, Styled, Window,
    div,
};

use super::Monitor;
use derisk_gpui_kit::{RightClick, frame::Frame};

impl Render for Monitor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let phone = Frame::is_phone(window);
        let entries = [
            (View::Processes, "view-list", t!("Processes")),
            (View::Resources, "utilities-system-monitor", t!("Resources")),
        ]
        .into_iter()
        .map(|(view, icon, label)| {
            let icon = self.glyphs.entry(icon, cx);
            Frame::nav_entry(cx, label, icon, label, self.app.view == view)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.app.view = view;
                    cx.notify();
                }))
                .into_any_element()
        })
        .collect();
        let navigation = Frame::navigation(cx, phone, t!("System Monitor"), entries);
        let page = match self.app.view {
            View::Processes => self.processes(phone, window, cx),
            View::Resources => self.resources(phone, cx),
        };
        let body = if phone {
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(navigation)
                .child(page)
        } else {
            div().size_full().flex().child(navigation).child(page)
        };
        let body = div().flex_1().min_h_0().child(body);
        self.root(cx)
            .child(self.menus())
            .child(RightClick::on(body, &self.focus, cx))
            .children(self.confirmation(window, cx))
            .children(self.right_click.menu())
    }
}
