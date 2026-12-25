//! A page's header and the bar along the bottom of the app.

use gpui::{AnyElement, App, Div, FontWeight, ParentElement, SharedString, Styled, div, px};
use mcsapi_components_gpui::{ScrollArea, Tokens};

use super::Frame;

impl Frame {
    /// How far under a bar's contents its scrollbar is: inside its padding.
    const UNDER: f32 = 9.0;

    /// The page's title and the line under it, with what acts on the whole
    /// page at its right (below it on a phone).
    #[must_use]
    pub fn header(
        cx: &App,
        phone: bool,
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
        actions: Vec<AnyElement>,
    ) -> Div {
        let t = Tokens::get(cx);
        let description = description.into();
        // Narrower than this beside the title, the buttons go under it.
        let text = div()
            .flex_1()
            .min_w(px(if phone { 0.0 } else { 220.0 }))
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(
                div()
                    .text_size(px(22.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .overflow_hidden()
                    .child(title.into()),
            )
            .children((!description.is_empty()).then(|| {
                div()
                    .text_size(px(13.0))
                    .text_color(t.muted_foreground)
                    .overflow_hidden()
                    .child(description)
            }));
        let buttons = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .children(actions);
        if phone {
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(text)
                .child(buttons)
        } else {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(12.0))
                .child(text)
                .child(buttons)
        }
    }

    /// A bar along the bottom of the app for what acts on the page:
    /// `status` on the left, `buttons` from the right.
    #[must_use]
    pub fn action_bar(cx: &App, status: Vec<AnyElement>, buttons: Vec<AnyElement>) -> Div {
        let t = Tokens::get(cx);
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(12.0))
            .px(px(16.0))
            .py(px(8.0))
            .bg(t.card)
            .border_t_1()
            .border_color(t.border)
            .child(
                div().flex_1().min_w_0().child(
                    ScrollArea::across("action-bar-status")
                        .bar_outside(Self::UNDER)
                        .items_center()
                        .gap(px(12.0))
                        .children(status),
                ),
            )
            .child(
                ScrollArea::across("action-bar-buttons")
                    .bar_outside(Self::UNDER)
                    .items_center()
                    .gap(px(8.0))
                    .children(buttons),
            )
    }
}
