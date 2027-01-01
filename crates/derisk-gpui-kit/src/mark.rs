//! What a row that sets something ends with, where the row is the control.

use gpui::{Div, ParentElement as _, Styled, div, prelude::FluentBuilder as _, px};
use mcsapi_components_gpui::Tokens;

/// The picture of a switch, or of a dot. It takes no clicks.
pub struct Mark;

impl Mark {
    /// How wide each of them is.
    #[must_use]
    pub const fn width() -> f32 {
        32.0
    }

    fn room() -> Div {
        div()
            .flex()
            .flex_none()
            .items_center()
            .w(px(Self::width()))
            .h(px(18.0))
    }

    /// A switch, drawn as mcsapi's `Switch`.
    #[must_use]
    pub fn switch(tokens: &Tokens, on: bool) -> Div {
        let (ground, edge, knob) = if on {
            (tokens.primary, tokens.primary, tokens.primary_foreground)
        } else {
            (tokens.field, tokens.border, tokens.foreground)
        };
        Self::room()
            .p(px(2.0))
            .rounded_full()
            .border_1()
            .border_color(edge)
            .bg(ground)
            .when(on, Styled::justify_end)
            .child(div().size(px(12.0)).rounded_full().bg(knob))
    }

    /// A dot, for the one of several that is `chosen`, and its room for the
    /// others.
    #[must_use]
    pub fn choice(tokens: &Tokens, chosen: bool) -> Div {
        let dot = div().size(px(8.0)).rounded_full().bg(tokens.primary);
        Self::room()
            .justify_center()
            .children(chosen.then_some(dot))
    }
}
