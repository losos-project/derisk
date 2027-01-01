//! The preview tab: the app the agent built, which runs as a window of
//! its own, and how it is doing.

use derisk_agent_preview::PreviewStatus;
use derisk_gpui_kit::frame::Frame;
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled as _, div, px};
use mcsapi_components_gpui::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Empty, ScrollArea, Tokens,
};

use super::{Agent, nav::Nav};

impl Agent {
    pub(super) fn preview_tab(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        let error = self.preview_error.clone();
        let Some(preview) = &mut self.preview else {
            return div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .children(error.map(|error| div().text_color(t.destructive).child(error)))
                .child(
                    Empty::new(t!("Nothing running yet"))
                        .icon("▶")
                        .description(
                            t!("Ask for an app in the chat. The agent builds it in Rust, and it opens as a window of its own."),
                        ),
                )
                .into_any_element();
        };
        let status = preview.status();
        let source = preview.source().label();
        let stderr = preview.stderr();
        let (text, variant) = match &status {
            PreviewStatus::Running => ("running", BadgeVariant::Default),
            PreviewStatus::Exited { .. } => ("stopped", BadgeVariant::Destructive),
        };
        let header = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(Badge::new(text).variant(variant))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .text_ellipsis()
                    .child(Nav::small_note(cx, source)),
            )
            .child(
                Button::new(t!("Restart"))
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(preview) = &this.preview {
                            let source = preview.source().clone();
                            this.run_preview(&source);
                        }
                        cx.notify();
                    })),
            )
            .child(
                Button::new(t!("Stop"))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.preview = None;
                        cx.notify();
                    })),
            );
        let line = match &status {
            PreviewStatus::Running => Nav::note(cx, t!("Open in its own window.")),
            PreviewStatus::Exited { message } => {
                div().text_color(t.destructive).child(message.clone())
            }
        };
        let log = (!stderr.is_empty()).then(|| {
            let text = Nav::code(cx, stderr.join("\n"));
            let text = ScrollArea::down("preview-stderr").up_to(360.0).child(text);
            let card = Frame::group().child(Nav::label(cx, "stderr")).child(text);
            div().flex_none().child(card)
        });
        let page = ScrollArea::down("preview")
            .bar_outside(Frame::BESIDE)
            .gap(px(8.0))
            .child(header)
            .child(line)
            .children(log);
        div().size_full().flex().child(page).into_any_element()
    }
}
