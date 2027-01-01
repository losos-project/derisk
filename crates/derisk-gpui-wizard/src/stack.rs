//! A column of a page's items.

use gpui::{AnyElement, Div, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::Measure;

/// A column of items, 3 px apart, where [`Stack::space`] adds
/// room under the item it follows, besides that gap.
#[derive(Default)]
pub struct Stack {
    items: Vec<(AnyElement, f32)>,
}

impl Stack {
    /// Under every item, before the next one.
    const ITEM_GAP: f32 = 3.0;

    /// An empty column.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// `item` under the ones so far.
    #[must_use]
    pub fn item(mut self, item: impl IntoElement) -> Self {
        self.items.push((item.into_any_element(), 0.0));
        self
    }

    /// `by` more room under the last item.
    #[must_use]
    pub fn space(mut self, by: f32) -> Self {
        if let Some((_, room)) = self.items.last_mut() {
            *room += by;
        }
        self
    }

    /// The column as an element to put in a page.
    #[must_use]
    pub fn into_div(self) -> Div {
        let mut column = div().flex().flex_col().gap(px(Self::ITEM_GAP));
        for (item, room) in self.items {
            column = column.child(div().pb(Measure::space(room)).child(item));
        }
        column
    }
}
