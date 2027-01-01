//! What the palette looks like.

use derisk_words::t;
use gpui::{
    Context, Div, FontWeight, InteractiveElement as _, IntoElement, ParentElement, Render, Role,
    Stateful, Styled, Window, div, px, relative,
};
use mcsapi_components_gpui::{Measure, Tokens};

use super::{Body, Palette, PaletteView, Place, Row, signs::Sign};
use crate::{bar::look::Look, overlay::Fit};
use derisk_gpui_kit::{
    frame::Frame,
    login::LoginLook,
    say::{Named, Reads},
};

impl PaletteView {
    /// Room around what is in the card.
    fn padding() -> f32 {
        Measure::space(10.0).into()
    }

    fn content(&mut self, palette: &Palette, look: &Look, cx: &mut Context<Self>) -> Stateful<Div> {
        let t = Tokens::get(cx);
        let width = palette.width - 2.0 * Self::padding();
        let (body, keys) = match &palette.body {
            Body::Search(rows, selected) => {
                let picked = rows.get(*selected);
                let keys = match picked.map(|row| row.place) {
                    Some(Place::Within) if picked.is_some_and(Row::dismisses) => {
                        t!("⬆⬇ select   Enter view   Delete dismiss   ⬅ fold   Esc close")
                            .to_owned()
                    }
                    _ if picked.is_some_and(Row::dismisses) => {
                        t!("⬆⬇ select   Enter view   Delete dismiss   Esc close").to_owned()
                    }
                    Some(Place::Folded) => t!("⬆⬇ select   ➡ open   Esc close").to_owned(),
                    Some(Place::Open) => t!("⬆⬇ select   ⬅ fold   Esc close").to_owned(),
                    Some(Place::Within) => {
                        t!("⬆⬇ select   Enter run   ⬅ fold   Esc close").to_owned()
                    }
                    Some(Place::Alone) | None => {
                        let listed = rows.iter().filter(|row| row.place != Place::Within);
                        let headings: Vec<_> = listed.map(|row| row.heading).collect();
                        Sign::after(t!("⬆⬇ select   Enter run   Esc close"), &headings)
                    }
                };
                (self.rows(rows, *selected, width, look, cx), keys)
            }
            Body::Chat(chat) => (
                self.chat(chat, look, cx).into_any_element(),
                t!("Enter send   Backspace back   Esc close").to_owned(),
            ),
        };
        let message = palette.message.clone().map(|message| {
            let line = div()
                .flex_none()
                .pt(Measure::space(9.0))
                .text_color(look.accent);
            line.reads("message", message)
        });
        div()
            .id("palette")
            .named(Role::Dialog, t!("Search and ask"))
            .relative()
            .flex_none()
            .w(px(width))
            .max_h(px(palette.height - 2.0 * Self::padding()))
            .flex()
            .flex_col()
            .child(self.field(palette, look, cx))
            .child(
                div()
                    .flex_none()
                    .mt(Measure::space(7.0))
                    .mb(Measure::space(5.0))
                    .h(px(1.0))
                    .bg(t.border),
            )
            .child(body)
            .children(message)
            .child(
                div()
                    .flex_none()
                    .pt(Measure::space(7.0))
                    .text_size(Measure::text(11.0))
                    .reads("keys", keys),
            )
    }
}

impl Render for PaletteView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = Look::new(true, 0.0, cx);
        let root = Frame::root(cx)
            .bg(look.fill)
            .p(px(Self::padding()))
            .text_size(Measure::text(13.0))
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
        root.child(content.child(Fit::around(Self::padding(), move || Self::title(revision))))
    }
}
