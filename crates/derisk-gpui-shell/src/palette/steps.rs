//! What the assistant does for a request, step by step.

use derisk_motion::{ease, f};
use derisk_nearest::Nearest;
use derisk_words::t;
use gpui::{
    AnyElement, Context, Div, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement as _, Styled, div, prelude::FluentBuilder as _, px, rgb,
};

use super::{Mark, PaletteView, Press, Step, Turn};
use crate::bar::look::Look;
use derisk_gpui_kit::say::Reads;

impl PaletteView {
    pub(super) fn step(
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
            let before: f32 = index.nearest();
            let delay = f(4) + f(3) * before;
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
                    .reads(SharedString::from(key), step.label.clone())
                    .aria_description(step.mark.name()),
            )
            .children(asks.then(|| answer(t!("Allow"), true, cx)))
            .children(asks.then(|| answer(t!("Don't allow"), false, cx)))
    }

    /// A step's mark. A done one's dot has come in as far as `drawn`.
    fn mark(&self, mark: Mark, drawn: f32, look: &Look) -> AnyElement {
        let (icon, color) = match mark {
            Mark::Done => {
                let dot = div().text_color(look.accent).opacity(drawn).child("●");
                return dot.into_any_element();
            }
            Mark::Waiting => ("view-refresh", look.dim()),
            Mark::Asking => ("dialog-question", look.accent),
            Mark::Failed => ("dialog-error", rgb(Self::WRONG).into()),
            Mark::Skipped => {
                let dot = div().text_color(look.dim()).child("·");
                return dot.into_any_element();
            }
        };
        let icon = self.glyphs.show(icon, 14.0, color);
        div()
            .flex_none()
            .size(px(14.0))
            .child(icon)
            .into_any_element()
    }
}
