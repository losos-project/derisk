//! Drawing the viewer: the header over the picture, and the action bar.

use derisk_viewer::{Step, Zoom};
use gpui::{
    Context, InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement, Render, Styled,
    Window, div, px,
};

use mcsapi_components_gpui::ScrollArea;

use super::Viewer;
use derisk_gpui_kit::frame::Frame;

impl Viewer {
    /// The arrows turn, + and - zoom, 0 fits and 1 is the actual size.
    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keys = &event.keystroke;
        if keys.modifiers.alt || keys.modifiers.platform {
            return;
        }
        match keys.key.as_str() {
            "left" => self.turn(Step::Previous, window, cx),
            "right" => self.turn(Step::Next, window, cx),
            "home" => self.turn(Step::First, window, cx),
            "end" => self.turn(Step::Last, window, cx),
            "+" | "=" => self.closer(1.0, window, cx),
            "-" => self.closer(-1.0, window, cx),
            "0" => self.zoom_to(Zoom::Fit, window, cx),
            "1" => self.zoom_to(Zoom::ACTUAL, window, cx),
            _ => return,
        }
        cx.stop_propagation();
    }
}

impl Render for Viewer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let phone = Frame::is_phone(window);
        // Narrower margins than a page of text has: the picture gets the room.
        // It scrolls once a long name leaves the picture too little of it.
        let stage = div().absolute().inset_0().flex().flex_col();
        let page = ScrollArea::down("viewer-page")
            .gap(px(12.0))
            .p(px(if phone { 12.0 } else { 16.0 }))
            .child(self.header(phone, cx).flex_none())
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h(px(120.0))
                    .child(stage.child(self.stage(window, cx))),
            );
        Frame::root(cx)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .child(page)
            .child(self.action_bar(phone, window, cx))
    }
}
