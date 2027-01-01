//! What was calculated, beside the keys or under them.

use derisk_calculator::format_number;
use derisk_words::t;
use gpui::{Context, Div, FontWeight, ParentElement, Styled, div, prelude::*, px};
use mcsapi_components_gpui::{ScrollArea, Tokens};

use super::Calculator;

impl Calculator {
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
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(t!("Nothing yet")),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(t.muted_foreground)
                            .child(t!("Results show up here.")),
                    ),
            );
        }
        let title = div()
            .pl(px(10.0))
            .text_size(px(16.0))
            .font_weight(FontWeight::SEMIBOLD)
            .child(t!("History"));
        div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(title)
            .child(entries)
    }
}
