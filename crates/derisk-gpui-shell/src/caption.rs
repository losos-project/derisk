//! What the agent says it is doing, written beside its cursor by GPUI inside
//! the compositor.

use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px, rgb, white};
use mcsapi_components_gpui::Measure;

use crate::overlay::{Answers, Fit, Overlay, Title};
use derisk_gpui_kit::{frame::Frame, login::LoginLook, say::Reads};

/// The window's root.
#[derive(Default)]
pub struct CaptionView {
    words: Option<String>,
}

impl Overlay for CaptionView {
    type Ask = String;
    type Reply = ();

    fn name() -> &'static str {
        "caption"
    }

    fn new(_: Answers<()>, _: &mut Context<Self>) -> Self {
        Self::default()
    }

    fn show(&mut self, words: Option<String>, _: &mut Window, cx: &mut Context<Self>) {
        self.words = words;
        cx.notify();
    }
}

impl CaptionView {
    /// The title of the window once `words` are in it.
    #[must_use]
    pub fn title(words: &str) -> String {
        Title::of::<Self>(words)
    }
}

impl Render for CaptionView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(words) = self.words.clone() else {
            return Frame::root(cx);
        };
        let said = words.clone();
        let chip = div()
            .relative()
            .flex_none()
            .px(Measure::space(5.0))
            .py(px(2.0))
            .whitespace_nowrap()
            .child(div().reads("said", said))
            .child(Fit::around(0.0, move || Self::title(&words)));
        Frame::root(cx)
            .items_start()
            .bg(rgb(0x0c_4a6e))
            .text_size(Measure::text(11.0))
            .line_height(gpui::relative(LoginLook::LEADING))
            .text_color(white())
            .child(chip)
    }
}
