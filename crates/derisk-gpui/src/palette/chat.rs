//! The conversation with the assistant.
//!
//! What came in while the palette is open moves as the film's does: the
//! steps come in one after another, each check draws itself in when its step
//! is done, and the reply fades in once every step has finished.

use derisk_motion::{ease, f};
use gpui::{
    AnyElement, ClickEvent, Context, Div, InteractiveElement as _, IntoElement, ParentElement,
    Stateful, StatefulInteractiveElement as _, Styled, div, prelude::FluentBuilder as _, px, rgb,
};

use super::{Chat, Did, Mark, PaletteView, Press, Step, Turn};
use crate::bar::look::Look;

impl PaletteView {
    /// What went wrong, in red.
    const WRONG: u32 = 0xef_4444;
    /// How high a line is at least.
    const LINE: f32 = 18.0;

    pub(super) fn chat(&mut self, chat: &Chat, look: &Look, cx: &mut Context<Self>) -> Div {
        // It takes the search's place.
        let shown = self.motion.appear("chat", 0.0, f(14), ease::SMOOTH);
        let body = div()
            .flex()
            .flex_col()
            .gap(px(3.0))
            .opacity(shown)
            .child(Self::above(chat, look, cx));
        if chat.turns.is_empty() {
            let hint = "Ask in plain words, e.g. \"open calculator and snap it right, \
                        then go to workspace 2\". Requests from other agents show up here too.";
            return body.child(div().text_color(look.dim()).child(hint));
        }
        let mut turns = div()
            .id("turns")
            .w_full()
            .max_h(px(9.0 * 40.0))
            .overflow_y_scroll()
            .track_scroll(&self.list)
            .flex()
            .flex_col()
            .gap(px(3.0));
        for turn in &chat.turns {
            turns = turns.child(self.turn(turn, chat.running, look, cx));
        }
        body.child(turns)
    }

    /// The line over the turns: who answers, and what can be done.
    fn above(chat: &Chat, look: &Look, cx: &mut Context<Self>) -> Div {
        let model = chat.model.as_ref().map(|model| format!("· {model}"));
        let press = |label: &'static str, press: Press, cx: &mut Context<Self>| {
            Self::pressable(label, press, cx).text_color(look.strong)
        };
        let running = chat.running && !chat.turns.is_empty();
        let stop = running.then(|| press("Stop", Press::Stop, cx));
        let clear = (!chat.turns.is_empty()).then(|| press("New", Press::Clear, cx));
        div()
            .h(px(Self::LINE))
            .flex()
            .items_center()
            .gap(px(8.0))
            .text_size(px(11.0))
            .text_color(look.dim())
            .child("Conversation")
            .children(model)
            .child(div().flex_1())
            .children(stop)
            .children(clear)
    }

    fn turn(&mut self, turn: &Turn, running: bool, look: &Look, cx: &mut Context<Self>) -> Div {
        let mut out = div().flex_none().pt(px(4.0)).flex().flex_col().gap(px(3.0));
        out = out.child(
            div()
                .min_h(px(Self::LINE))
                .flex()
                .items_baseline()
                .gap(px(8.0))
                .child(
                    div()
                        .flex_none()
                        .text_size(px(11.0))
                        .text_color(look.accent)
                        .child(turn.who),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_color(look.strong)
                        .child(turn.request.clone()),
                ),
        );
        for (index, step) in turn.steps.iter().enumerate() {
            out = out.child(self.step(turn, index, step, running, look, cx));
        }
        let shown = if turn.fresh && turn.settled {
            let key = format!("reply {}", turn.id);
            self.motion.appear(&key, 0.0, f(11), ease::SMOOTH)
        } else {
            1.0
        };
        let color = if turn.failed {
            rgb(Self::WRONG).into()
        } else {
            look.dim()
        };
        let reply = div()
            .min_h(px(Self::LINE))
            .pl(px(12.0))
            .text_color(color)
            .opacity(shown);
        out.child(reply.child(turn.reply.clone()))
    }

    fn step(
        &mut self,
        turn: &Turn,
        index: usize,
        step: &Step,
        running: bool,
        look: &Look,
        cx: &mut Context<Self>,
    ) -> Div {
        let key = format!("step {} {index}", turn.id);
        let shown = if turn.fresh {
            let delay = f(4) + f(3) * index as f32;
            self.motion.appear(&key, delay, f(12), ease::OUT)
        } else {
            1.0
        };
        let drawn = if turn.fresh && step.mark == Mark::Done {
            let key = format!("{key} done");
            self.motion.appear(&key, 0.0, f(8), ease::OUT)
        } else {
            1.0
        };
        let skipped = step.mark == Mark::Skipped;
        let asks = running && step.mark == Mark::Asking;
        let answer = |label, allow, cx: &mut Context<Self>| {
            Self::pressable(label, Press::Allow(allow), cx)
                .px(px(4.0))
                .rounded(px(2.0))
                .bg(look.menu)
                .text_size(px(11.0))
        };
        div()
            .min_h(px(Self::LINE))
            .pl(px(12.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .opacity(shown)
            .child(self.mark(step.mark, drawn, look))
            .child(
                div()
                    .when(skipped, |label| label.text_color(look.dim()))
                    .child(step.label.clone()),
            )
            .children(asks.then(|| answer("Allow", true, cx)))
            .children(asks.then(|| answer("Don't allow", false, cx)))
    }

    /// A step's icon, `drawn` so far from the left.
    fn mark(&self, mark: Mark, drawn: f32, look: &Look) -> AnyElement {
        let (icon, color) = match mark {
            Mark::Done => ("object-select", look.accent),
            Mark::Waiting => ("view-refresh", look.dim()),
            Mark::Asking => ("dialog-question", look.accent),
            Mark::Failed => ("dialog-error", rgb(Self::WRONG).into()),
            Mark::Skipped => {
                let dot = div().text_color(look.dim()).child("·");
                return dot.into_any_element();
            }
        };
        let icon = self.glyphs.show(icon, 14.0, color);
        let seen = div().w(px(14.0 * drawn)).h_full().overflow_hidden();
        div()
            .flex_none()
            .size(px(14.0))
            .child(seen.child(icon))
            .into_any_element()
    }

    /// `label`, which presses `press`.
    fn pressable(label: &'static str, press: Press, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id(label)
            .flex_none()
            .child(label)
            .on_click(cx.listener(move |this, _: &ClickEvent, _, _| {
                this.reply(Did::Pressed(press.clone()));
            }))
    }
}
