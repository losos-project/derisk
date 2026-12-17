//! A scrolling list to pick one row from.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Div, ElementId, InteractiveElement as _, IntoElement, ParentElement,
    ScrollStrategy, SharedString, StatefulInteractiveElement as _, Styled, UniformListScrollHandle,
    Window, div, prelude::FluentBuilder as _, px, uniform_list,
};
use mcsapi_components_gpui::Tokens;

/// What a click on a row does.
type Pick = dyn Fn(usize, &mut Window, &mut App);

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
}

/// A list that fills the height it is given, drawing only the rows in view
/// (time zones are hundreds). The view keeps the [`UniformListScrollHandle`]
/// so it can bring the current choice into view when a page opens.
#[must_use = "turn it into an element with `element`"]
pub struct Rows {
    id: SharedString,
    items: Vec<Row>,
    selected: Option<usize>,
    scroll: UniformListScrollHandle,
    on_pick: Rc<Pick>,
}

impl Rows {
    /// How tall a row is.
    const HEIGHT: f32 = 40.0;

    /// A list called `id` of `items`, `selected` marked, tracked by `scroll`.
    pub fn new(
        id: impl Into<SharedString>,
        items: Vec<Row>,
        selected: Option<usize>,
        scroll: &UniformListScrollHandle,
    ) -> Self {
        Self {
            id: id.into(),
            items,
            selected,
            scroll: scroll.clone(),
            on_pick: Rc::new(|_, _, _| {}),
        }
    }

    /// Calls `handler` with the row clicked.
    pub fn on_pick(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_pick = Rc::new(handler);
        self
    }

    /// Brings `row` to the middle of the list.
    pub fn show(scroll: &UniformListScrollHandle, row: usize) {
        scroll.scroll_to_item(row, ScrollStrategy::Center);
    }

    /// The list, in a frame that takes the room it is given.
    pub fn element(self, cx: &App) -> Div {
        let t = Tokens::get(cx);
        let Self {
            id,
            items,
            selected,
            scroll,
            on_pick,
        } = self;
        let count = items.len();
        let list = uniform_list(ElementId::from(id.clone()), count, move |range, _, _| {
            range
                .map(|i| Self::row(&t, &id, i, &items[i], selected == Some(i), &on_pick))
                .collect::<Vec<_>>()
        })
        .track_scroll(&scroll)
        .size_full();
        // The frame is drawn over the rows, as egui strokes it, so they start
        // at its edge.
        div()
            .relative()
            .flex_1()
            .min_h(px(120.0))
            .pt(px(1.0))
            .child(list)
            .child(
                div()
                    .absolute()
                    .size_full()
                    .border_1()
                    .border_color(t.border)
                    .rounded(t.radius),
            )
    }

    fn row(
        t: &Tokens,
        id: &SharedString,
        index: usize,
        item: &Row,
        selected: bool,
        on_pick: &Rc<Pick>,
    ) -> AnyElement {
        let on_pick = on_pick.clone();
        let hover = t.hover;
        let inner = div()
            .size_full()
            .px(px(12.0))
            .flex()
            .items_center()
            .justify_between()
            .rounded(t.radius)
            .when(selected, |row| {
                row.bg(t.primary.opacity(0.22))
                    .border_1()
                    .border_color(t.primary)
            })
            .when(!selected, |row| row.hover(move |row| row.bg(hover)))
            .child(div().child(item.title.clone()))
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(t.muted_foreground)
                    .child(item.detail.clone()),
            );
        div()
            .id(ElementId::NamedInteger(id.clone(), index as u64))
            .w_full()
            .h(px(Self::HEIGHT))
            .px(px(4.0))
            .py(px(2.0))
            .on_click(move |_, window, cx| on_pick(index, window, cx))
            .child(inner)
            .into_any_element()
    }
}
