//! The buttons under a page.

use derisk_words::t;
use gpui::{
    Div, FontWeight, InteractiveElement as _, ParentElement, SharedString, Stateful,
    StatefulInteractiveElement as _, Styled, div, prelude::FluentBuilder as _, px,
    transparent_black,
};
use mcsapi_components_gpui::{Measure, Tokens};

use super::forward::{Forward, Handler};

/// The front page's buttons: as tall as a thumb, one of them filled.
#[derive(Clone, Copy, Debug)]
pub struct Press;

impl Press {
    /// The one that goes on.
    pub fn forward(forward: Forward, t: &Tokens) -> Stateful<Div> {
        let (fill, words) = if forward.destructive {
            (t.destructive, t.destructive_foreground)
        } else {
            (t.primary, t.primary_foreground)
        };
        let label = forward.label.into();
        // Another button to GPUI, so the focus a click left on Next is not on
        // the one that erases, where Enter would press it.
        let id = if forward.destructive {
            "wizard-erase"
        } else {
            "wizard-forward"
        };
        Self::button(id, label, forward.enabled, forward.on_click, t)
            .bg(fill)
            .border_color(fill)
            .text_color(words)
    }

    /// The one that goes back.
    pub fn back(on_click: Handler, t: &Tokens) -> Stateful<Div> {
        let hover = t.hover;
        Self::button("wizard-back", t!("Back").into(), true, on_click, t)
            .bg(transparent_black())
            .border_color(t.foreground.opacity(0.55))
            .text_color(t.foreground)
            .hover(move |button| button.bg(hover))
    }

    fn button(
        id: &'static str,
        label: SharedString,
        enabled: bool,
        on_click: Handler,
        t: &Tokens,
    ) -> Stateful<Div> {
        let ring = t.ring;
        div()
            .id(id)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .h(Measure::control(48.0))
            .px(Measure::space(22.0))
            .rounded(px(10.0))
            .border_2()
            .text_size(Measure::text(16.0))
            .font_weight(FontWeight::SEMIBOLD)
            .child(label)
            .when(!enabled, |button| button.opacity(0.4))
            .when(enabled, |button| {
                button
                    .focusable()
                    .cursor_pointer()
                    .focus(move |button| button.border_color(ring))
                    .on_click(on_click)
            })
    }
}
