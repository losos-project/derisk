//! Drawing Settings: pages beside the sidebar, over the action bar.

use gpui::{
    Context, IntoElement, ParentElement, Render, Styled, Window, div, prelude::FluentBuilder as _,
    px,
};

use mcsapi_components_gpui::ScrollArea;

use super::{SettingsWindow, room::Room};
use derisk_gpui_kit::frame::{Frame, Page};

impl Render for SettingsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.phone = Frame::is_phone(window);
        let phone = self.phone;
        self.room = Room::new(phone, f32::from(window.viewport_size().width));
        let open = self.app.page;
        // Each page keeps its own place.
        let content = ScrollArea::both(format!("settings-{}", open.action()))
            .bar_outside(Frame::BESIDE)
            .gap(px(12.0))
            .child(Frame::header(
                cx,
                phone,
                open.label(),
                open.description(),
                Vec::new(),
            ))
            .child(
                Frame::card(cx)
                    .min_w(px(self.room.card()))
                    .p(px(16.0))
                    .child(self.page_body(cx)),
            );
        let body = div()
            .size_full()
            .flex()
            .when(phone, Styled::flex_col)
            .child(self.sidebar(cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(Page::new().show(phone, content)),
            );
        Frame::root(cx)
            .child(div().flex_1().min_h_0().child(body))
            .child(self.action_bar(cx))
    }
}
