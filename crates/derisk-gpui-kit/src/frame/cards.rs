//! Groups, alerts, rows and meters: what a page is made of.

use gpui::{
    App, Div, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement, Stateful,
    Styled, div, prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::{Measure, Tokens};

use super::Frame;

impl Frame {
    /// Things that belong together on a page, straight on its background.
    #[must_use]
    pub fn group() -> Div {
        div().flex_none().flex().flex_col().gap(Measure::space(8.0))
    }

    /// What is wrong, on a raised fill with a stripe of the warning colour
    /// down its left edge: the only thing on a page with a frame.
    #[must_use]
    pub fn alert(cx: &App, content: impl IntoElement) -> Div {
        let t = Tokens::get(cx);
        div()
            .flex_none()
            .flex()
            .bg(t.card)
            .border_1()
            .border_color(t.border)
            .rounded(t.card_radius())
            .overflow_hidden()
            .child(div().w(px(4.0)).flex_none().bg(t.destructive))
            .child(div().flex_1().min_w_0().child(content))
    }

    /// `colour` faint enough to fill behind text: the open page's and the
    /// selected row's fill.
    #[must_use]
    pub fn tint(colour: Hsla) -> Hsla {
        colour.opacity(0.18)
    }

    /// A clickable row of a list, as a sidebar's page is drawn: rounded, in
    /// the accent's tint while selected, the hover colour under the pointer.
    #[must_use]
    pub fn list_row(cx: &App, id: impl Into<ElementId>, selected: bool) -> Stateful<Div> {
        let t = Tokens::get(cx);
        let hover = t.hover;
        div()
            .id(id)
            .flex()
            .items_center()
            .flex_none()
            .h(Measure::control(34.0))
            .rounded(t.radius)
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
