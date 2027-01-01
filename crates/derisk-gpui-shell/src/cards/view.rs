//! The notifications' state between frames.

use gpui::{Context, Window};

use super::{Cards, Reply};
use crate::overlay::{Answers, Overlay, Slots};
use derisk_gpui_kit::glyph::Glyphs;

/// The window's root: the cards, and where they were drawn.
pub struct CardsView {
    pub(super) cards: Cards,
    pub(super) glyphs: Glyphs,
    pub(super) slots: Slots,
    answers: Answers<Reply>,
}

impl Overlay for CardsView {
    type Ask = Cards;
    type Reply = Reply;

    fn name() -> &'static str {
        "cards"
    }

    fn new(answers: Answers<Reply>, _: &mut Context<Self>) -> Self {
        Self {
            cards: Cards::default(),
            glyphs: Glyphs::default(),
            slots: Slots::default(),
            answers,
        }
    }

    fn show(&mut self, cards: Option<Cards>, _: &mut Window, cx: &mut Context<Self>) {
        self.cards = cards.unwrap_or_default();
        cx.notify();
    }
}

impl CardsView {
    pub(super) fn reply(&self, reply: Reply) {
        (self.answers)(reply);
    }
}
