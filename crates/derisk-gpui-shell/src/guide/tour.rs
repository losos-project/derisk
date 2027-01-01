//! One step of the tour.

use derisk_words::t;
use gpui::{Context, Div, ParentElement, Styled, div, px};

use super::{Drawn, GuideView, Press, Tour, parts::Parts};
use crate::bar::look::Look;
use derisk_gpui_kit::say::Reads;

impl GuideView {
    pub(super) fn tour(tour: &Tour, drawn: Drawn, look: &Look, cx: &mut Context<Self>) -> Div {
        let (step, last) = (drawn.step, drawn.step + 1 == tour.steps);
        let skip = (!last).then(|| Self::button(t!("Skip tour"), Press::Close, look, cx));
        let back = (step > 0).then(|| Self::button(t!("Back"), Press::Back, look, cx));
        let next = Self::filled(
            if last { t!("Done") } else { t!("Next") },
            Press::Next,
            look.accent,
            cx,
        )
        .text_color(look.on_accent());
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .text_size(px(9.0))
                    .text_color(look.ink.opacity(0.6))
                    .reads(
                        "step",
                        t!("%{step} of %{steps}", step = step + 1, steps = tour.steps),
                    ),
            )
            .child(
                div()
                    .pt(px(Parts::GAP))
                    .text_size(px(18.0))
                    .text_color(look.strong)
                    .child(tour.title.clone()),
            )
            .child(
                div()
                    .pt(px(2.0 * Parts::GAP + 1.0))
                    .reads("body", tour.body),
            )
            .child(
                div()
                    .pt(px(12.0 + Parts::GAP))
                    .flex()
                    .gap(px(8.0))
                    .children(skip)
                    .child(div().flex_1())
                    .children(back)
                    .child(next),
            )
    }
}
