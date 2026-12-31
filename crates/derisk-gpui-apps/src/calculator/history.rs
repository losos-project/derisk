//! What was calculated, beside the keys or under them.

use derisk_calculator::format_number;
use gpui::{Context, Div, FontWeight, ParentElement, Styled, div, prelude::*, px};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, ScrollArea, Tokens};

use super::Calculator;

impl Calculator {
    /// The card around the field, and around the history.
    pub(super) fn card(t: &Tokens) -> Div {
        div()
            .bg(t.card)
            .border_1()
            .border_color(t.border)
            .rounded(t.card_radius())
    }

    pub(super) fn clear_history(&mut self, cx: &mut Context<Self>) {
        self.app.history.clear();
        cx.notify();
    }

    /// The results so far, each a way back to its expression.
    pub(super) fn history(&self, t: &Tokens, cx: &mut Context<Self>) -> Div {
        let mut entries = ScrollArea::down("history").gap(px(2.0));
        for (index, (expression, value)) in self.app.history.iter().enumerate() {
            let reuse = expression.clone();
            entries = entries.child(
                div()
                    .id(("entry", index))
                    .flex()
                    .flex_col()
                    .items_end()
                    .px(px(10.0))
                    .py(px(6.0))
                    .rounded(t.radius)
                    .hover(|style| style.bg(t.hover))
                    .cursor_pointer()
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(t.muted_foreground)
                            .child(expression.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(17.0))
                            .child(format!("= {}", format_number(*value))),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.app.input.clone_from(&reuse);
                        this.sync(cx);
                    })),
            );
        }
        if self.app.history.is_empty() {
            entries = entries.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .py(px(24.0))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("Nothing yet"))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(t.muted_foreground)
                            .child("Results show up here."),
                    ),
            );
        }
        Self::card(t)
            .flex()
            .flex_col()
            .gap(px(4.0))
            .p(px(6.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .pl(px(8.0))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(16.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("History"),
                    )
                    .child(
                        Button::new("Clear")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(|this, _, _, cx| this.clear_history(cx))),
                    ),
            )
            .child(entries)
    }
}
