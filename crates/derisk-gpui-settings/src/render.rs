//! Drawing Settings: pages beside the sidebar, under the menu.

use gpui::{
    Context, IntoElement, ParentElement, Render, Styled, Window, div, prelude::FluentBuilder as _,
    px,
};

use mcsapi_components_gpui::{Measure, ScrollArea};

use super::{SettingsWindow, room::Room};
use derisk_gpui_kit::{
    RightClick,
    frame::{Frame, Page},
};

impl Render for SettingsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.phone = Frame::is_phone(window);
        let phone = self.phone;
        self.room = Room::new(phone, f32::from(window.viewport_size().width));
        let open = self.app.page;
        // Each page keeps its own place.
        let content = ScrollArea::both(format!("settings-{}", open.action()));
        // This page scrolls to what a search found.
        #[cfg(not(target_family = "wasm"))]
        let content = if open == derisk_settings::Page::Wallpaper {
            content.track(self.wallhaven.place())
        } else {
            content
        };
        let content = content.bar_outside(Frame::BESIDE).child(
            div()
                .flex_none()
                .min_w(px(self.room.page()))
                .child(self.page_body(cx)),
        );
        // Over what scrolls, so that Save is never out of sight.
        let content = div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(Measure::space(12.0))
            .child(self.header(cx).flex_none())
            .child(content);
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
        let body = div().flex_1().min_h_0().child(body);
        self.root(cx)
            .child(self.menus())
            .child(RightClick::on(body, &self.focus, cx))
            .children(self.question(window, cx))
            .children(self.right_click.menu())
    }
}
