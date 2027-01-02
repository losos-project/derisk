//! What a system's program asks before it sets the system up, with a button
//! for each answer.

use derisk_gpui_kit::frame::Frame;
use derisk_guests::{Answer, Question};
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::{Button, ButtonVariant, Measure};

use super::Compatibility;

impl Compatibility {
    pub(super) fn question_card(question: &Question, cx: &mut Context<Self>) -> AnyElement {
        let answers = question.answers().iter().cloned().map(Some);
        // None of them is the one to press: it is the person's own decision.
        let buttons = answers.chain([None]).map(|answer| {
            let label = answer.as_ref().map_or(t!("Cancel"), Answer::label);
            Button::new(label.to_owned())
                .variant(ButtonVariant::Outline)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(page) = this.systems.shown_mut() {
                        page.answer(answer.as_ref());
                    }
                    cx.notify();
                }))
        });
        let buttons = div()
            .flex()
            .flex_wrap()
            .gap(Measure::space(8.0))
            .pt(Measure::space(4.0))
            .children(buttons);
        Frame::group()
            .child(Self::bold(question.title().to_owned()))
            .child(div().child(question.text().to_owned()))
            .child(buttons)
            .into_any_element()
    }
}
