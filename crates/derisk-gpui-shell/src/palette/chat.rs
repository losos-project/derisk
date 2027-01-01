//! The conversation with the assistant.
//!
//! What came in while the palette is open moves as the film's does: the
//! steps come in one after another, each check draws itself in when its step
//! is done, and the reply fades in once every step has finished.

use derisk_motion::{ease, f};
use derisk_words::t;
use gpui::{
    ClickEvent, Context, Div, InteractiveElement as _, ParentElement, Role, Stateful,
    StatefulInteractiveElement as _, Styled, div, px, rgb,
};
use mcsapi_components_gpui::ScrollArea;

use super::{Chat, Did, PaletteView, Press, Turn};
use crate::bar::look::Look;
use derisk_gpui_kit::say::{Named, Reads};

impl PaletteView {
    /// What went wrong, in red.
    pub(super) const WRONG: u32 = 0xef_4444;
    /// How high a line is at least.
    pub(super) const LINE: f32 = 18.0;

    pub(super) fn chat(&mut self, chat: &Chat, look: &Look, cx: &mut Context<Self>) -> Div {
        // It takes the search's place.
        let shown = self.motion.appear("chat", 0.0, f(14), ease::SMOOTH);
        let body = div()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(3.0))
            .opacity(shown)
            .child(Self::above(chat, look, cx));
        if chat.turns.is_empty() {
            let hint = t!(
                "Ask in plain words, e.g. \"open calculator and snap it right, \
                        then go to workspace 2\". Requests from other agents show up here too."
            );
            return body.child(div().text_color(look.dim()).reads("hint", hint));
        }
        let mut turns = ScrollArea::down("turns")
            .hug()
            .track(&self.list)
            .named(Role::Log, t!("Conversation"))
            .w_full()
            .gap(px(3.0));
        for turn in &chat.turns {
            turns = turns.child(self.turn(turn, chat.running, look, cx));
        }
        body.child(Self::at_most(9.0 * 40.0, turns))
    }

    /// The line over the turns: who answers, and what can be done.
    fn above(chat: &Chat, look: &Look, cx: &mut Context<Self>) -> Div {
        let model = chat.model.as_ref().map(|model| format!("· {model}"));
        let press = |label: &'static str, press: Press, cx: &mut Context<Self>| {
            Self::pressable(label, press, cx).text_color(look.strong)
        };
        let running = chat.running && !chat.turns.is_empty();
        let stop = running.then(|| press(t!("Stop"), Press::Stop, cx));
        let clear = (!chat.turns.is_empty()).then(|| press(t!("New"), Press::Clear, cx));
        div()
            .flex_none()
            .h(px(Self::LINE))
            .flex()
            .items_center()
            .gap(px(8.0))
            .text_size(px(11.0))
            .text_color(look.dim())
            .child(t!("Conversation"))
            .children(model.map(|model| div().reads("model", model)))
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
                        .reads(("request", turn.id), turn.request.clone()),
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
        out.child(reply.reads(("reply", turn.id), turn.reply.clone()))
    }

    /// `label`, which presses `press`.
    pub(super) fn pressable(
        label: &'static str,
        press: Press,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        div()
            .id(label)
            .named(Role::Button, label)
            .flex_none()
            .child(label)
            .on_click(cx.listener(move |this, _: &ClickEvent, _, _| {
                this.reply(Did::Pressed(press.clone()));
            }))
    }
}
