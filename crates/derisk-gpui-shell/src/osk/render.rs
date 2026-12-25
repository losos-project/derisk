//! What the keyboard looks like.

use gpui::{
    Context, Div, Hsla, IntoElement, ParentElement, Render, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::Tokens;

use super::{Board, Cap, Face, Fill, OskView, Place, Word};
use crate::{bar::look::Look, overlay::Fit};
use derisk_gpui_kit::frame::Frame;

/// The colours of the keyboard.
struct Paint {
    /// The board's, and the text on it.
    look: Look,
    /// A plain key's.
    key: Hsla,
    line: Hsla,
}

impl Paint {
    fn fill(&self, fill: Fill) -> Hsla {
        let accent = self.look.accent;
        match fill {
            Fill::Plain => self.key,
            Fill::Other => self.line.opacity(0.45),
            Fill::Held => accent.opacity(0.35),
            Fill::Shift => accent.opacity(0.25),
            Fill::Lock => accent.opacity(0.55),
        }
    }
}

impl Place {
    /// A box here with its content in the middle.
    fn cell(self) -> Div {
        div()
            .absolute()
            .left(px(self.left))
            .top(px(self.top))
            .w(px(self.width))
            .h(px(self.height))
            .flex()
            .items_center()
            .justify_center()
    }
}

impl OskView {
    /// The size of a letter, of another key's label, and of an icon.
    const LETTER: f32 = 20.0;
    const LABEL: f32 = 15.0;
    const ICON: f32 = 20.0;
    /// The size of a suggested word.
    const WORD: f32 = 16.0;

    fn word(index: usize, word: &Word, paint: &Paint) -> Div {
        let line = div()
            .absolute()
            .left_0()
            .top(px(10.0))
            .bottom(px(10.0))
            .w(px(1.0))
            .bg(paint.line);
        let held = word.held && word.text.is_some();
        let glow = div()
            .absolute()
            .inset(px(3.0))
            .rounded(px(8.0))
            .bg(paint.look.accent.opacity(0.2));
        let text = div().text_size(px(Self::WORD)).max_w_full().truncate();
        word.place
            .cell()
            .px(px(6.0))
            .when(index > 0, |cell| cell.child(line))
            .when(held, |cell| cell.child(glow))
            .children(word.text.clone().map(|word| text.child(word)))
    }

    fn cap(&mut self, cap: &Cap, paint: &Paint) -> Div {
        let heat = self.heat(cap);
        let accent = paint.look.accent;
        let ink = match cap.fill {
            _ if heat > 0.5 => paint.key,
            Fill::Shift | Fill::Lock => accent,
            _ => paint.look.ink,
        };
        let text = |size: f32, text: &str| div().text_size(px(size)).child(text.to_owned());
        let face = match &cap.face {
            Face::Letter(letter) => text(Self::LETTER, letter).into_any_element(),
            Face::Label(label) => text(Self::LABEL, label).into_any_element(),
            Face::Icon(icon) => self.glyphs.show(icon, Self::ICON, ink),
        };
        let fill = paint.look.fill.blend(paint.fill(cap.fill));
        cap.place
            .cell()
            .rounded(px(6.0))
            .bg(fill.blend(accent.opacity(heat)))
            .text_color(ink)
            .child(face)
    }

    fn board(&mut self, board: &Board, cx: &mut Context<Self>) -> Div {
        let paint = Paint {
            look: Look::new(true, 0.0, cx),
            key: Look::new(false, 0.0, cx).fill,
            line: Tokens::get(cx).border,
        };
        let words = board.words.iter().enumerate();
        let words: Vec<_> = words
            .map(|(at, word)| Self::word(at, word, &paint))
            .collect();
        let caps: Vec<_> = board.caps.iter().map(|cap| self.cap(cap, &paint)).collect();
        let (width, height) = board.size;
        let opening = board.opening;
        div()
            .relative()
            .flex_none()
            .w(px(width))
            .h(px(height))
            .bg(paint.look.fill)
            .text_color(paint.look.ink)
            .child(div().absolute().top_0().w_full().h(px(1.0)).bg(paint.line))
            .children(words)
            .children(caps)
            .child(Fit::around(0.0, move || Self::title(opening)))
    }
}

impl Render for OskView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = Frame::root(cx);
        let Some(board) = self.board.take() else {
            return root;
        };
        self.motion.start(board.pace);
        let keys = self.board(&board, cx);
        self.board = Some(board);
        self.motion.finish(window);
        root.child(keys)
    }
}
