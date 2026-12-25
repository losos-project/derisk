//! Drawing the monitor: pages beside the sidebar, over the action bar.

use derisk_monitor::View;
use gpui::{
    Context, IntoElement, ParentElement, Render, StatefulInteractiveElement as _, Styled, Window,
    div,
};

use super::Monitor;
use derisk_gpui_kit::frame::Frame;

impl Render for Monitor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let phone = Frame::is_phone(window);
        let entries = [
            (View::Processes, "Processes"),
            (View::Resources, "Resources"),
        ]
        .into_iter()
        .map(|(view, label)| {
            Frame::nav_entry(cx, label, label, self.app.view == view)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.app.view = view;
                    cx.notify();
                }))
                .into_any_element()
        })
        .collect();
        let navigation = Frame::navigation(cx, phone, "System Monitor", entries);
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
        Frame::root(cx)
            .child(div().flex_1().min_h_0().child(body))
            .child(self.action_bar(cx))
    }
}
