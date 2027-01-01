//! The small pieces of a page: a notice, work in progress, the steps.

use gpui::{Div, ElementId, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, px};
use mcsapi_components_gpui::{ScrollArea, Spinner, Tokens};

use super::Stack;
use derisk_gpui_kit::frame::Frame;

/// A note under the controls.
pub fn notice(t: &Tokens, text: impl Into<SharedString>) -> Div {
    div().text_color(t.muted_foreground).child(text.into())
}

/// An error, filled so it is read on any picture.
pub fn alarm(t: &Tokens, text: impl Into<SharedString>) -> Div {
    div()
        .px(px(16.0))
        .py(px(12.0))
        .rounded(t.radius)
        .bg(t.destructive)
        .text_color(t.destructive_foreground)
        .font_weight(FontWeight::MEDIUM)
        .child(text.into())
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

/// How [`steps`] marks the step under way.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Current {
    /// A spinner, for work of minutes.
    Spins,
    /// A filled dot, for work of an hour: a spinner redraws the window all
    /// that time, on processors the work could use.
    Rests,
    /// A cross: the work stopped there.
    Failed,
}

impl Current {
    /// The mark of a step that takes minutes, or has `failed`.
    #[must_use]
    pub fn minutes(failed: bool) -> Self {
        if failed { Self::Failed } else { Self::Spins }
    }
}

/// The steps of work in progress: a full dot for a done one, the current one
/// marked as `under_way` says, an empty dot for the rest.
pub fn steps<'a>(
    t: &Tokens,
    labels: impl IntoIterator<Item = &'a str>,
    current: usize,
    under_way: Current,
) -> Div {
    let mut list = Stack::new();
    for (i, label) in labels.into_iter().enumerate() {
        let mark: gpui::AnyElement = if i == current && under_way == Current::Spins {
            Spinner::new().size(16.0).into_any_element()
        } else {
            let (mark, color) = if i < current {
                ("●", t.foreground)
            } else if i == current && under_way == Current::Failed {
                ("✖", t.foreground)
            } else if i == current {
                ("●", t.primary)
            } else {
                ("○", t.muted_foreground)
            };
            div()
                .w(px(16.0))
                .flex_none()
                .text_color(color)
                .child(mark)
                .into_any_element()
        };
        let text = div().flex_1().min_w_0().child(label.to_owned());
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
    filled(ScrollArea::down(id).child(content))
}

/// A page's room, all of it `area`'s.
#[must_use]
pub fn filled(area: ScrollArea) -> Div {
    div()
        .size_full()
        .flex()
        .child(area.bar_outside(Frame::BESIDE))
}
