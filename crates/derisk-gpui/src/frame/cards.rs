//! Cards, rows and meters: what a page is made of.

use gpui::{
    App, Div, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement, Stateful,
    Styled, div, prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::Tokens;

use super::Frame;

impl Frame {
    /// A card: the theme's card fill, border and corner radius.
    #[must_use]
    pub fn card(cx: &App) -> Div {
        let t = Tokens::get(cx);
        div()
            .flex_none()
            .bg(t.card)
            .border_1()
            .border_color(t.border)
            .rounded(t.card_radius())
            .overflow_hidden()
    }

    /// A card holding `content` with a stripe of `colour` down its left
    /// edge, as a machine's label or a warning marks one.
    #[must_use]
    pub fn striped_card(cx: &App, colour: Hsla, content: impl IntoElement) -> Div {
        Self::card(cx)
            .flex()
            .child(div().w(px(4.0)).flex_none().bg(colour))
            .child(div().flex_1().min_w_0().child(content))
    }

    /// `colour` faint enough to fill behind text: the open page's and the
    /// selected row's fill.
    #[must_use]
    pub fn tint(colour: Hsla) -> Hsla {
        colour.opacity(0.18)
    }

    /// A clickable row in a card's list, filled as a sidebar's page is: the
    /// accent's tint while selected, the hover colour under the pointer.
    #[must_use]
    pub fn list_row(cx: &App, id: impl Into<ElementId>, selected: bool) -> Stateful<Div> {
        let t = Tokens::get(cx);
        let hover = t.hover;
        div()
            .id(id)
            .flex()
            .items_center()
            .h(px(34.0))
            .cursor_pointer()
            .when_else(
                selected,
                |row| row.bg(Self::tint(t.primary)),
                move |row| row.hover(move |style| style.bg(hover)),
            )
    }

    /// A bar `fraction` full (0 to 1) in the accent, on the track fields use.
    #[must_use]
    pub fn meter(cx: &App, fraction: f32) -> Div {
        let t = Tokens::get(cx);
        div()
            .h(px(8.0))
            .w_full()
            .rounded(px(4.0))
            .bg(t.field)
            .child(
                div()
                    .h_full()
                    .w(gpui::relative(fraction.clamp(0.0, 1.0)))
                    .rounded(px(4.0))
                    .bg(t.primary),
            )
    }
}
