//! The notifications' state between frames.

use std::{cell::RefCell, rc::Rc};

use gpui::{Context, Window};

use super::{Cards, Reply, Slot};
use crate::{
    glyph::Glyphs,
    overlay::{Answers, Overlay},
};

/// The window's root: the cards, and where they were drawn.
pub struct CardsView {
    pub(super) cards: Cards,
    pub(super) glyphs: Glyphs,
    pub(super) slots: Rc<RefCell<Vec<Slot>>>,
    answers: Answers<Reply>,
}

impl Overlay for CardsView {
    type Ask = Cards;
    type Reply = Reply;
    const NAME: &'static str = "cards";

    fn new(answers: Answers<Reply>, _: &mut Context<Self>) -> Self {
        Self {
            cards: Cards::default(),
            glyphs: Glyphs::default(),
            slots: Rc::default(),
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
