//! Drawing Settings: pages beside the sidebar, over the action bar.

use gpui::{
    Context, InteractiveElement as _, IntoElement, ParentElement, Render,
    StatefulInteractiveElement as _, Styled, Window, div, prelude::FluentBuilder as _, px,
};

use super::SettingsWindow;
use crate::frame::{Frame, Page};

impl Render for SettingsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.phone = Frame::is_phone(window);
        let phone = self.phone;
        let open = self.app.page;
        let content = div()
            .id("settings-page")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(Frame::header(
                cx,
                phone,
                open.label(),
                open.description(),
                Vec::new(),
            ))
            .child(Frame::card(cx).p(px(16.0)).child(self.page_body(cx)));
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
