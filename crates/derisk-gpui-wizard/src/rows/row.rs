//! One row of the list.

use std::rc::Rc;

use gpui::{
    AnyElement, Div, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement,
    Role, SharedString, StatefulInteractiveElement as _, Styled, Toggled, div,
    prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::Tokens;

use super::{Pick, Rows};

/// One row of a [`Rows`] list.
#[derive(Clone, Debug, Default)]
pub struct Row {
    /// The main text.
    pub title: String,
    /// Smaller text after it, right-aligned: a code, a size, a signal.
    pub detail: String,
}

impl Row {
    /// A row with a `title` and a `detail`.
    pub fn new(title: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            detail: detail.into(),
        }
    }

    /// The row, `at` its place in the list so named. `several` ends it with
    /// a switch, for a list several rows can be picked from.
    pub(super) fn element(
        &self,
        t: &Tokens,
        (list, index): (&SharedString, usize),
        selected: bool,
        several: bool,
        on_pick: &Rc<Pick>,
    ) -> AnyElement {
        let on_pick = on_pick.clone();
        let hover = t.hover;
        // A switch says it where there is one; its accent needs a plain row.
        let filled = selected && !several;
        let inner = div()
            .size_full()
            .px(px(12.0))
            .flex()
            .items_center()
            .gap(px(12.0))
            .rounded(t.radius)
            .when(filled, |row| {
                row.bg(t.primary)
                    .text_color(t.primary_foreground)
                    .font_weight(FontWeight::SEMIBOLD)
            })
            .when(!filled, |row| row.hover(move |row| row.bg(hover)))
            // A long name wraps, so the detail is never pushed out of the row.
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .line_clamp(2)
                    .child(self.title.clone()),
            )
            .child(
                div()
                    .text_size(px(13.0))
                    .when(!filled, |detail| detail.text_color(t.muted_foreground))
                    .child(self.detail.clone()),
            )
            .when(several, |row| row.child(Self::switch(t, selected)));
        div()
            .id(ElementId::NamedInteger(list.clone(), index as u64))
            .when(several, |row| {
                row.role(Role::Switch)
                    .aria_label(format!("{}, {}", self.title, self.detail))
                    .aria_toggled(Toggled::from(selected))
            })
            .w_full()
            .h(px(Rows::HEIGHT))
            .cursor_pointer()
            .on_click(move |_, window, cx| on_pick(index, window, cx))
            .child(inner)
            .into_any_element()
    }

    /// The switch of a row several can be picked with, drawn as mcsapi's
    /// `Switch`. The row is the control, so this takes no clicks.
    fn switch(t: &Tokens, on: bool) -> Div {
        let (ground, edge, knob) = if on {
            (t.primary, t.primary, t.primary_foreground)
        } else {
            (t.field, t.border, t.muted_foreground)
        };
        div()
            .flex()
            .flex_none()
            .items_center()
            .w(px(32.0))
            .h(px(18.0))
            .p(px(2.0))
            .rounded_full()
            .border_1()
            .border_color(edge)
            .bg(ground)
            .when(on, Styled::justify_end)
            .child(div().size(px(12.0)).rounded_full().bg(knob))
    }
}
