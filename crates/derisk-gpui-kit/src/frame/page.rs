//! The page beside the sidebar: a centred column with room around it.

use gpui::{Div, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::Measure;

use super::Width;

/// An app's page: a column no wider than
/// [`Width::Column`] ([`Width::Wide`] for tables and tiles), centred.
#[derive(Clone, Copy, Debug, Default)]
pub struct Page {
    wide: bool,
}

impl Page {
    /// A page of rows.
    #[must_use]
    pub const fn new() -> Self {
        Self { wide: false }
    }

    /// A page of tables or tiles, which gain from the room.
    #[must_use]
    pub const fn wide(mut self) -> Self {
        self.wide = true;
        self
    }

    /// `content` laid out on the page, with the margins a phone gets or not.
    #[must_use]
    pub fn show(self, phone: bool, content: impl IntoElement) -> Div {
        let (side, top) = if phone { (12.0, 12.0) } else { (32.0, 28.0) };
        let column = if self.wide {
            Width::Wide
        } else {
            Width::Column
        };
        div()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .flex()
            .flex_col()
            .items_center()
            .px(Measure::space(side))
            .py(Measure::space(top))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .w_full()
                    .max_w(px(column.pixels()))
                    .flex()
                    .flex_col()
                    .gap(Measure::space(12.0))
                    .child(content),
            )
    }
}
