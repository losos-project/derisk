//! The text itself, straight on the window's background.

use derisk_gpui_kit::{RightClick, frame::Frame};
use gpui::{
    AnyElement, App, Context, Focusable as _, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, Pixels, SharedString, Styled as _, TextRun, Window, div, font, px,
};
use mcsapi_components_gpui::{ScrollArea, Tokens};

use super::Editor;

impl Editor {
    /// The text's size in pixels.
    pub(super) const SIZE: f32 = 14.0;

    /// The text, which scrolls both ways. A click beside its lines goes to
    /// it as one on them does.
    pub(super) fn area(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let (monospace, _) = Frame::monospace(cx);
        let widest = self.widest(&monospace, window, cx);
        let text = div().flex_none().w_full().min_w(widest);
        let area = div()
            .flex_1()
            .min_h_0()
            .flex()
            .font_family(monospace)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    let text = this.text.focus_handle(cx);
                    if !text.is_focused(window) {
                        window.focus(&text, cx);
                    }
                }),
            )
            .child(ScrollArea::both("editor-text").child(text.child(self.text.clone())));
        RightClick::on(area, &self.text.focus_handle(cx), cx).into_any_element()
    }

    /// How wide the longest line is, with room for the cursor after it.
    fn widest(&self, family: &SharedString, window: &Window, cx: &App) -> Pixels {
        let color = Tokens::get(cx).foreground;
        let widths = self.app.document.text.split('\n').map(|line| {
            let run = TextRun {
                len: line.len(),
                font: font(family.clone()),
                color,
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let line = SharedString::from(line.to_owned());
            let text = window.text_system();
            text.shape_line(line, px(Self::SIZE), &[run], None).width
        });
        widths.fold(Pixels::ZERO, Pixels::max) + px(4.0)
    }
}
