//! Drawing the viewer: the header over the picture, under the menus.

use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div};
use mcsapi_components_gpui::{Measure, ScrollArea};

use super::Viewer;
use derisk_gpui_kit::{RightClick, frame::Frame};

impl Render for Viewer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let phone = Frame::is_phone(window);
        // Narrower margins than a page of text has: the picture gets the room.
        // It scrolls once a long name leaves the picture too little of it.
        let stage = div().absolute().inset_0().flex().flex_col();
        let page = ScrollArea::down("viewer-page")
            .gap(Measure::space(12.0))
            .p(Measure::space(if phone { 12.0 } else { 16.0 }))
            .child(self.header(phone, cx).flex_none())
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h(Measure::control(120.0))
                    .child(stage.child(self.stage(window, cx))),
            );
        let page = div().flex_1().min_h_0().flex().flex_col().child(page);
        self.root(cx)
            .child(self.menus())
            .child(RightClick::on(page, &self.focus, cx))
            .children(self.right_click.menu())
    }
}
