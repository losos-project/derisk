//! What the palette looks like: the layout the shell's egui one had.

use gpui::{
    Context, Div, FontWeight, IntoElement, ParentElement, Render, Styled, Window, div, px, relative,
};
use mcsapi_components_gpui::Tokens;

use super::{Body, Palette, PaletteView};
use crate::{bar::look::Look, frame::Frame, login::LoginLook, overlay::Fit};

impl PaletteView {
    /// Room around what is in the card.
    const PADDING: f32 = 10.0;

    fn content(&mut self, palette: &Palette, look: &Look, cx: &mut Context<Self>) -> Div {
        let t = Tokens::get(cx);
        let width = palette.width - 2.0 * Self::PADDING;
        let (body, keys) = match &palette.body {
            Body::Search(rows, selected) => (
                self.rows(rows, *selected, width, look, cx),
                "⬆⬇ select   Enter run   Esc close   > commands   @ windows   / files   ? ask",
            ),
            Body::Chat(chat) => (
                self.chat(chat, look, cx).into_any_element(),
                "Enter ask   Backspace back to search   Esc close",
            ),
        };
        let message = palette.message.clone().map(|message| {
            let line = div().pt(px(9.0)).text_color(look.accent);
            line.child(message)
        });
        div()
            .relative()
            .flex_none()
            .w(px(width))
            .flex()
            .flex_col()
            .child(self.field(palette, look, cx))
            .child(div().mt(px(7.0)).mb(px(5.0)).h(px(1.0)).bg(t.border))
            .child(body)
            .children(message)
            .child(
                div()
                    .pt(px(7.0))
                    .text_size(px(11.0))
                    .text_color(look.dim())
                    .child(keys),
            )
    }
}

impl Render for PaletteView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = Look::new(true, 0.0, cx);
        let root = Frame::root(cx)
            .bg(look.fill)
            .p(px(Self::PADDING))
            .text_size(px(13.0))
            .font_weight(FontWeight::NORMAL)
            .line_height(relative(LoginLook::LEADING));
        let Some(palette) = self.palette.take() else {
            return root;
        };
        self.motion.start(palette.pace);
        let revision = palette.revision;
        let content = self.content(&palette, &look, cx);
        self.palette = Some(palette);
        self.motion.finish(window);
        root.child(content.child(Fit::around(Self::PADDING, move || Self::title(revision))))
    }
}
