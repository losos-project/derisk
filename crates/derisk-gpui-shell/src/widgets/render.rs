//! What the column looks like.

use derisk_words::t;
use gpui::{
    Context, Div, InteractiveElement as _, IntoElement, ParentElement, Render, Role,
    StatefulInteractiveElement as _, Styled, Window, div, px, relative,
};
use mcsapi_components_gpui::Measure;

use super::{Board, WidgetsView};
use crate::{bar::look::Look, overlay::Fit};
use derisk_gpui_kit::{frame::Frame, login::LoginLook, say::Named};

impl WidgetsView {
    /// Room around what is in a card, its edge included.
    const PADDING: f32 = 13.0;
    /// Between two cards.
    const APART: f32 = 16.0;

    fn board(&mut self, board: &Board, look: &Look, cx: &mut Context<Self>) -> Div {
        self.opening = board.opening;
        let mut cards = Vec::new();
        for (index, card) in board.cards.iter().enumerate() {
            let parts = card.parts.iter();
            let parts = parts.enumerate();
            let parts: Vec<_> = parts
                .map(|(part, what)| self.part(card, part, what, look, cx))
                .collect();
            cards.push(
                div()
                    .id(index)
                    .named(Role::ListItem, card.name().unwrap_or_default().to_owned())
                    .relative()
                    .flex_none()
                    .p(Measure::space(Self::PADDING))
                    .flex()
                    .flex_col()
                    .gap(Measure::space(3.0))
                    .children(parts)
                    .child(self.slots.note(Self::slot(board.opening, index))),
            );
        }
        let slots = self.slots.clone();
        div()
            .group("column")
            .relative()
            .flex_none()
            .w(px(board.size.0))
            .h(px(board.size.1))
            .child(
                div()
                    .id("cards")
                    .named(Role::List, t!("Widgets"))
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.list)
                    .flex()
                    .flex_col()
                    .gap(Measure::space(Self::APART))
                    .children(cards),
            )
            .children(self.scrolled(look))
            .child(Fit::around(0.0, move || slots.title::<Self>()))
    }

    /// Where the column is scrolled to, while the pointer is on it and it
    /// does not all fit.
    fn scrolled(&self, look: &Look) -> Option<Div> {
        let height = self.list.bounds().size.height.as_f32();
        let more = self.list.max_offset().y.as_f32();
        let part = height / (height + more);
        let top = -self.list.offset().y.as_f32() * part;
        let bar = div().absolute().right_0().top(px(top)).w(px(2.0));
        let bar = bar.h(px(height * part)).invisible();
        (more > 0.5).then(|| {
            let quiet = look.quiet;
            bar.group_hover("column", move |bar| bar.visible().bg(quiet))
        })
    }
}

impl Render for WidgetsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = Look::new(true, 0.0, cx);
        let root = Frame::root(cx)
            .bg(look.fill)
            .text_size(Measure::text(Self::TEXT))
            .text_color(look.ink)
            .line_height(relative(LoginLook::LEADING));
        self.slots.clear();
        self.tell_typing(window, cx);
        let Some(board) = self.board.take() else {
            return root;
        };
        self.motion.start(board.pace);
        let column = self.board(&board, &look, cx);
        self.board = Some(board);
        self.motion.finish(window);
        root.child(column)
    }
}
