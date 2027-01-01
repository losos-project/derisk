//! The column's state between frames.

use std::collections::HashMap;

use gpui::{AnyWindowHandle, Context, Entity, Focusable as _, ScrollHandle, Subscription, Window};
use mcsapi_components_gpui::TextInput;

use super::{Board, Did, Reply};
use crate::overlay::{Answers, Hand, Motion, Overlay, Slots};
use derisk_gpui_kit::glyph::Glyphs;

/// The window's root: the cards, and what is typed in their fields, which
/// the plugins never see. It is kept for the session.
pub struct WidgetsView {
    pub(super) board: Option<Board>,
    pub(super) glyphs: Glyphs,
    pub(super) motion: Motion,
    pub(super) slots: Slots,
    pub(super) list: ScrollHandle,
    pub(super) fields: HashMap<String, Entity<TextInput>>,
    /// The field that has the keyboard.
    pub(super) typed: Option<String>,
    pub(super) opening: u64,
    pub(super) window: Option<AnyWindowHandle>,
    pub(super) hand: Hand,
    answers: Answers<Reply>,
    _keys: Subscription,
}

impl Overlay for WidgetsView {
    type Ask = Board;
    type Reply = Reply;

    fn name() -> &'static str {
        "widgets"
    }

    fn new(answers: Answers<Reply>, cx: &mut Context<Self>) -> Self {
        Self {
            board: None,
            glyphs: Glyphs::default(),
            motion: Motion::default(),
            slots: Slots::default(),
            list: ScrollHandle::new(),
            fields: HashMap::new(),
            typed: None,
            opening: 0,
            window: None,
            hand: Hand::default(),
            answers,
            _keys: Self::watch_keys(cx),
        }
    }

    fn show(&mut self, board: Option<Board>, window: &mut Window, cx: &mut Context<Self>) {
        self.window = Some(window.window_handle());
        let blur = |board: &Option<Board>| board.as_ref().map(|board| board.blur);
        if blur(&self.board) != blur(&board) {
            window.blur(cx);
        }
        self.board = board;
        cx.notify();
    }
}

impl WidgetsView {
    /// The size of text, as in the rest of the desktop's chrome.
    pub(super) const TEXT: f32 = 13.0;

    /// What card `index` is called in the window's title the time the
    /// overview is opened that `opening` counts: a card of another time is
    /// another one.
    #[must_use]
    pub fn slot(opening: u64, index: usize) -> u64 {
        opening * 1000 + index as u64
    }

    pub(super) fn reply(&self, did: Did) {
        (self.answers)((self.hand, did));
    }

    /// Looks up which field has the keyboard, and tells the session when one
    /// gets it or loses it.
    pub(super) fn tell_typing(&mut self, window: &Window, cx: &Context<Self>) {
        let mut fields = self.fields.iter();
        let typed = fields.find(|(_, field)| field.focus_handle(cx).is_focused(window));
        let typed = typed.map(|(key, _)| key.clone());
        if self.typed.is_some() != typed.is_some() {
            self.reply(Did::Typing(typed.is_some()));
        }
        self.typed = typed;
    }
}
