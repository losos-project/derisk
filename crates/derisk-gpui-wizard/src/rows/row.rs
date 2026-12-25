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

    /// The row, `at` its place in the list so named. `tickable` puts a box
    /// at its start, for a list several rows can be picked from.
    pub(super) fn element(
        &self,
        t: &Tokens,
        (list, index): (&SharedString, usize),
        selected: bool,
        tickable: bool,
        on_pick: &Rc<Pick>,
    ) -> AnyElement {
        let on_pick = on_pick.clone();
        let hover = t.hover;
        let inner = div()
            .size_full()
            .px(px(12.0))
            .flex()
            .items_center()
            .gap(px(12.0))
            .rounded(t.radius)
            .when(selected, |row| {
                row.bg(t.primary)
                    .text_color(t.primary_foreground)
                    .font_weight(FontWeight::SEMIBOLD)
            })
            .when(!selected, |row| row.hover(move |row| row.bg(hover)))
            .when(tickable, |row| row.child(Self::tick(t, selected)))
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
                    .when(!selected, |detail| detail.text_color(t.muted_foreground))
                    .child(self.detail.clone()),
            );
        div()
            .id(ElementId::NamedInteger(list.clone(), index as u64))
            .when(tickable, |row| {
                row.role(Role::CheckBox)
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

    /// The box of a row several can be picked with, as mcsapi's Checkbox
    /// draws one, in colours that show on a picked row.
    fn tick(t: &Tokens, ticked: bool) -> Div {
        let colour = if ticked {
            t.primary_foreground
        } else {
            t.muted_foreground
        };
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(16.0))
            .rounded(px(4.0))
            .border_1()
            .border_color(colour)
            .text_size(px(12.0))
            .when(ticked, |tick| tick.child("✓"))
    }
}
