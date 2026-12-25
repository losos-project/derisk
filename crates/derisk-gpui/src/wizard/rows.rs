//! A scrolling list to pick one row from, or several.

use std::{collections::BTreeSet, rc::Rc};

use gpui::{
    AnyElement, App, Div, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement, Role, ScrollStrategy, SharedString, StatefulInteractiveElement as _, Styled,
    Toggled, UniformListScrollHandle, Window, div, prelude::FluentBuilder as _, px, uniform_list,
};
use mcsapi_components_gpui::{ScrollBar, Tokens};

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

    /// The row, `at` its place in the list so named. `tickable` puts a box
    /// at its start, for a list several rows can be picked from.
    fn element(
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
                    .flex_none()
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
    /// How tall a row is.
    const HEIGHT: f32 = 44.0;
    /// The room round about the rows.
    const INSET: f32 = 5.0;
    /// A list too long for its page keeps this much of itself.
    const LEAST: f32 = 142.0;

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

    /// Puts a box to tick on every row where `several` can be picked.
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
                    let ticked = selected.contains(&i);
                    items[i].element(&t, (&name, i), ticked, several, &on_pick)
                })
                .collect::<Vec<_>>()
        })
        .track_scroll(&scroll)
        .size_full();
        let tall = Self::HEIGHT * count as f32 + 2.0 * Self::INSET;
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
