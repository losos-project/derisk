//! Drawing the editor: the page over the action bar.

use gpui::{
    Context, InteractiveElement as _, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use mcsapi_components_gpui::{ErrorAlert, Input, ScrollArea, Textarea};

use super::Editor;
use derisk_gpui_kit::frame::{Frame, Page};

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let phone = Frame::is_phone(window);
        let error = self.app.error().map(|error| {
            ErrorAlert::new(error).on_dismiss(cx.listener(|this, (): &(), _, cx| {
                this.app.error = None;
                this.app.status = None;
                cx.notify();
            }))
        });
        let (monospace, monospace_size) = Frame::monospace(cx);
        let editor = Frame::card(cx).flex_1().min_h_0().flex().flex_col().child(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                // Set around the area, where the field measures its lines.
                .font_family(monospace)
                .text_size(gpui::px(monospace_size))
                .child(
                    ScrollArea::both("editor-text")
                        .child(Textarea::new(&self.text).rows(24).wide()),
                ),
        );
        let content = Frame::column("editor-page")
            .child(self.header(phone, cx))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(div().child("Location"))
                    .child(div().flex_1().child(Input::new(&self.location))),
            )
            .children(self.confirmation(cx))
            .children(self.find_bar(phone, cx))
            .children(error)
            .child(Frame::list(editor));
        let page = Page::new().wide().show(phone, content);
        Frame::root(cx)
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                let keys = &event.keystroke;
                if keys.modifiers.control && keys.key == "s" {
                    this.save(cx);
                } else if keys.modifiers.control && keys.key == "f" {
                    this.app.show_find = !this.app.show_find;
                    cx.notify();
                }
            }))
            .child(page)
            .child(self.action_bar(cx))
    }
}
