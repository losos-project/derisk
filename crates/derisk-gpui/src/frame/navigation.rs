//! The app's pages: a sidebar, or a row of tabs on a phone.

use gpui::{
    AnyElement, App, Div, ElementId, InteractiveElement as _, IntoElement, ParentElement, Stateful,
    StatefulInteractiveElement as _, Styled, div, prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::Tokens;

use super::Frame;

impl Frame {
    /// The pages down the left, or across the top on a phone. `entries`
    /// come from [`Frame::nav_entry`].
    #[must_use]
    pub fn navigation(cx: &App, phone: bool, title: &str, entries: Vec<AnyElement>) -> AnyElement {
        let t = Tokens::get(cx);
        if phone {
            return div()
                .id("navigation-tabs")
                .flex_none()
                .flex()
                .overflow_x_scroll()
                .gap(px(4.0))
                .px(px(8.0))
                .py(px(6.0))
                .border_b_1()
                .border_color(t.border)
                .children(entries)
                .into_any_element();
        }
        div()
            .id("navigation-list")
            .flex_none()
            .w(px(220.0))
            .h_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .p(px(12.0))
            .border_r_1()
            .border_color(t.border)
            .child(
                div()
                    .px(px(10.0))
                    .pb(px(6.0))
                    .text_size(px(12.0))
                    .text_color(t.muted_foreground)
                    .child(title.to_owned()),
            )
            .children(entries)
            .into_any_element()
    }

    /// One page in the navigation, filled with the accent's tint while
    /// open and the hover colour under the pointer. Add `on_click` to it.
    #[must_use]
    pub fn nav_entry(cx: &App, id: impl Into<ElementId>, label: &str, open: bool) -> Stateful<Div> {
        Self::nav_item(cx, id, open).child(label.to_owned())
    }

    /// [`Frame::nav_entry`] without its text, for an entry that draws its
    /// own, such as a machine with the colour of its label beside it.
    #[must_use]
    pub fn nav_item(cx: &App, id: impl Into<ElementId>, open: bool) -> Stateful<Div> {
        let t = Tokens::get(cx);
        let hover = t.hover;
        div()
            .id(id)
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.0))
            .px(px(10.0))
            .py(px(6.0))
            .rounded(t.radius)
            .cursor_pointer()
            .when_else(
                open,
                |entry| entry.bg(Self::tint(t.primary)),
                move |entry| entry.hover(move |style| style.bg(hover)),
            )
    }
}
