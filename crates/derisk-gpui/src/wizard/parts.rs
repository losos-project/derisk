//! The small pieces of a page: a notice, work in progress, the steps.

use gpui::{
    Div, ElementId, InteractiveElement as _, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement as _, Styled, div, px,
};
use mcsapi_components_gpui::{Alert, AlertVariant, Spinner, Tokens};

use super::Stack;

/// An error, or a note, under the controls.
pub fn notice(t: &Tokens, text: impl Into<SharedString>, error: bool) -> Div {
    let text = text.into();
    if error {
        div().child(Alert::new(text).variant(AlertVariant::Destructive))
    } else {
        div().text_color(t.muted_foreground).child(text)
    }
}

/// A spinner with a line beside it, for work in progress.
pub fn busy(text: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(14.0))
        .child(Spinner::new().size(18.0))
        .child(text.into())
}

/// The steps of work in progress: done ones ticked, the current one with a
/// spinner (or a cross when it failed), the rest dimmed.
pub fn steps<'a>(
    t: &Tokens,
    labels: impl IntoIterator<Item = &'a str>,
    current: usize,
    failed: bool,
) -> Div {
    let mut list = Stack::new();
    for (i, label) in labels.into_iter().enumerate() {
        let mark: gpui::AnyElement = if i == current && !failed {
            Spinner::new().size(16.0).into_any_element()
        } else {
            let (mark, color) = if i < current {
                ("✔", t.primary)
            } else if i == current {
                ("✖", t.destructive)
            } else {
                ("○", t.muted_foreground)
            };
            div()
                .w(px(16.0))
                .text_color(color)
                .child(mark)
                .into_any_element()
        };
        let text = div().child(label.to_owned());
        let row = div()
            .flex()
            .items_center()
            .min_h(px(18.0))
            .gap(px(16.0))
            .child(mark)
            .child(if i > current {
                text.text_color(t.muted_foreground)
            } else {
                text
            });
        list = list.item(row).space(6.0);
    }
    list.into_div()
}

/// `content` in a column that scrolls when it is taller than the room.
pub fn scrolling(id: impl Into<ElementId>, content: impl IntoElement) -> Div {
    div().size_full().child(
        div()
            .id(id)
            .size_full()
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .child(content),
    )
}
