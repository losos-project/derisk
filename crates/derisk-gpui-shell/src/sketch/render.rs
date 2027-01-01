//! Drawing the pictures.

use gpui::{
    Context, Div, Hsla, IntoElement, ParentElement, Render, Styled, Window, div, px, relative,
};
use mcsapi_components_gpui::{Measure, Tokens};

use super::{Ground, Ink, Mark, Part, Sketch};
use crate::{
    bar::look::Look,
    overlay::{Answers, Fit, Overlay, Slots},
};
use derisk_gpui_kit::{frame::Frame, glyph::Glyphs, login::LoginLook};

/// The window's root. The session has the pointer, so nothing answers.
#[derive(Default)]
pub struct SketchView {
    sketch: Sketch,
    glyphs: Glyphs,
    slots: Slots,
}

impl Overlay for SketchView {
    type Ask = Sketch;
    type Reply = ();

    fn name() -> &'static str {
        "sketch"
    }

    fn new(_: Answers<()>, _: &mut Context<Self>) -> Self {
        Self::default()
    }

    fn show(&mut self, sketch: Option<Sketch>, _: &mut Window, cx: &mut Context<Self>) {
        self.sketch = sketch.unwrap_or_default();
        cx.notify();
    }
}

impl SketchView {
    /// A box whose middle is at `at`, with what is in it in its middle.
    fn around(at: (f32, f32), size: (f32, f32)) -> Div {
        div()
            .absolute()
            .left(px(at.0 - size.0 / 2.0))
            .top(px(at.1 - size.1 / 2.0))
            .w(px(size.0))
            .h(px(size.1))
            .flex()
            .items_center()
            .justify_center()
    }

    fn ink(ink: Ink, look: &Look) -> Hsla {
        match ink {
            Ink::Normal => look.ink,
            Ink::Accent => look.accent,
        }
    }

    fn mark(&self, mark: &Mark, look: &Look, ground: Hsla, line: Hsla) -> Div {
        match mark {
            Mark::Window([left, top, width, height]) => {
                let middle = (left + width / 2.0, top + height / 2.0);
                Self::around(middle, (*width, *height))
                    .rounded(px(3.0))
                    .bg(line.opacity(0.35))
                    .border_1()
                    .border_color(line)
            }
            Mark::Icon {
                at,
                side,
                icon,
                ink,
            } => {
                let look = Look {
                    ink: Self::ink(*ink, look),
                    ..look.clone()
                };
                Self::around(*at, (*side, *side)).child(icon.draw(*side, &self.glyphs, &look))
            }
            Mark::Words {
                at,
                width,
                size,
                icon,
                text,
                ink,
            } => {
                let icon = icon.as_ref();
                let side = (size * 1.3).round();
                Self::around(*at, (*width, (size * LoginLook::LEADING).max(side).ceil()))
                    .gap(px((size * 0.45).round()))
                    .text_size(px(*size))
                    .text_color(Self::ink(*ink, look))
                    .children(icon.map(|icon| icon.draw(side, &self.glyphs, look)))
                    .child(div().min_w_0().truncate().child(text.clone()))
            }
            Mark::Number(number) => Self::around((16.0, 16.0), (20.0, 20.0))
                .rounded(px(6.0))
                .bg(ground)
                .child(number.clone()),
        }
    }

    fn part(&self, part: &Part, cx: &Context<Self>) -> Div {
        let look = Look::new(true, 0.0, cx);
        let ground = Look::new(false, 0.0, cx).fill;
        let line = Tokens::get(cx).border;
        let marks = part.marks.iter();
        div()
            .relative()
            .flex_none()
            .w(px(part.size.0))
            .h(px(part.size.1))
            .overflow_hidden()
            .bg(match part.ground {
                Ground::Surface => look.fill,
                Ground::Background => ground,
            })
            .children(marks.map(|mark| self.mark(mark, &look, ground, line)))
            .child(self.slots.note(part.id))
    }
}

impl Render for SketchView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = Look::new(true, 0.0, cx);
        let root = Frame::root(cx)
            .bg(look.fill)
            .text_size(Measure::text(13.0))
            .text_color(look.ink)
            .line_height(relative(LoginLook::LEADING));
        self.slots.clear();
        if self.sketch.parts.is_empty() {
            return root;
        }
        let parts = self.sketch.parts.iter().map(|part| self.part(part, cx));
        let slots = self.slots.clone();
        root.child(
            div()
                .relative()
                .flex_none()
                .flex()
                .flex_col()
                .items_start()
                .children(parts.collect::<Vec<_>>())
                .child(Fit::around(0.0, move || slots.title::<Self>())),
        )
        .items_start()
    }
}
