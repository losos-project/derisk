//! A column that spaces its items as the egui pages did.

use gpui::{AnyElement, Div, IntoElement, ParentElement, Styled, div, px};

/// A column of items, 3 px apart, where [`Stack::space`] is egui's
/// `add_space`: room under the item it follows, besides that gap.
#[derive(Default)]
pub struct Stack {
    items: Vec<(AnyElement, f32)>,
}

impl Stack {
    /// What egui puts under every widget before the next one.
    const ITEM_GAP: f32 = 3.0;

    /// An empty column.
    pub fn new() -> Self {
        Self::default()
    }

    /// `item` under the ones so far.
    pub fn item(mut self, item: impl IntoElement) -> Self {
        self.items.push((item.into_any_element(), 0.0));
        self
    }

    /// `by` more room under the last item.
    pub fn space(mut self, by: f32) -> Self {
        if let Some((_, room)) = self.items.last_mut() {
            *room += by;
        }
        self
    }

    /// The column as an element to put in a page.
    pub fn into_div(self) -> Div {
        let mut column = div().flex().flex_col().gap(px(Self::ITEM_GAP));
        for (item, room) in self.items {
            column = column.child(div().pb(px(room)).child(item));
        }
        column
    }
}
