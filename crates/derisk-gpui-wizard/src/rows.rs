//! A scrolling list to pick one row from, or several.

mod row;

use std::{collections::BTreeSet, rc::Rc};

use derisk_nearest::Nearest;
use gpui::{
    App, Div, ElementId, ParentElement, Pixels, ScrollStrategy, SharedString, Styled,
    UniformListScrollHandle, Window, div, px, uniform_list,
};
use mcsapi_components_gpui::{Measure, ScrollBar, Tokens};

pub use row::Row;

/// What a click on a row does.
type Pick = dyn Fn(usize, &mut Window, &mut App);

/// A list that shrinks to the height it is given, drawing only the rows in view
/// (time zones are hundreds). The view keeps the [`UniformListScrollHandle`]
/// so it can bring the current choice into view when a page opens.
#[must_use = "turn it into an element with `element`"]
pub struct Rows {
    id: SharedString,
    items: Vec<Row>,
    selected: BTreeSet<usize>,
    several: bool,
    scroll: UniformListScrollHandle,
    on_pick: Rc<Pick>,
}

impl Rows {
    /// The room round about the rows.
    const INSET: f32 = 5.0;
    /// A list too long for its page keeps this much of itself.
    const LEAST: f32 = 142.0;

    /// How tall a row is.
    fn height() -> Pixels {
        Measure::control(44.0)
    }

    /// A list called `id` of `items`, `selected` marked (an
    /// `Option` for a list with one choice), tracked by `scroll`.
    pub fn new(
        id: impl Into<SharedString>,
        items: Vec<Row>,
        selected: impl IntoIterator<Item = usize>,
        scroll: &UniformListScrollHandle,
    ) -> Self {
        Self {
            id: id.into(),
            items,
            selected: selected.into_iter().collect(),
            several: false,
            scroll: scroll.clone(),
            on_pick: Rc::new(|_, _, _| {}),
        }
    }

    /// Puts a switch on every row where `several` can be picked.
    pub fn several(mut self, several: bool) -> Self {
        self.several = several;
        self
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

    /// The list, as tall as its rows where there is room for them all.
    pub fn element(self, cx: &App) -> Div {
        let t = Tokens::get(cx);
        let Self {
            id,
            items,
            selected,
            several,
            scroll,
            on_pick,
        } = self;
        let count = items.len();
        let name = id.clone();
        let list = uniform_list(ElementId::from(id.clone()), count, move |range, _, _| {
            range
                .map(|i| {
                    let on = selected.contains(&i);
                    items[i].element(&t, (&name, i), on, several, &on_pick)
                })
                .collect::<Vec<_>>()
        })
        .track_scroll(&scroll)
        .size_full();
        let rows: f32 = count.nearest();
        let tall = f32::from(Self::height()) * rows + 2.0 * Self::INSET;
        div()
            .relative()
            .h(px(tall))
            .min_h(px(tall.min(Self::LEAST)))
            .p(px(Self::INSET))
            .rounded(t.radius + px(Self::INSET))
            .bg(t.field)
            .child(list)
            .child(ScrollBar::new(id, &scroll))
    }
}
