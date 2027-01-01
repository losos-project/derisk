//! The page beside the sidebar, with room around it.

use gpui::{Div, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px};
use mcsapi_components_gpui::Measure;

use super::Width;

/// An app's page. It fills the window, so that what stands at the end of a
/// row is at the window's edge.
#[derive(Clone, Copy, Debug, Default)]
pub struct Page {
    text: bool,
}

impl Page {
    /// A page of rows, tables or tiles.
    #[must_use]
    pub const fn new() -> Self {
        Self { text: false }
    }

    /// A page to read, centred and no wider than [`Width::Wide`].
    #[must_use]
    pub const fn text(mut self) -> Self {
        self.text = true;
        self
    }

    /// `content` laid out on the page, with the margins a phone gets or not.
    #[must_use]
    pub fn show(self, phone: bool, content: impl IntoElement) -> Div {
        let (side, top) = if phone { (12.0, 12.0) } else { (32.0, 28.0) };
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
                    .when(self.text, |page| page.max_w(px(Width::Wide.pixels())))
                    .flex()
                    .flex_col()
                    .gap(Measure::space(12.0))
                    .child(content),
            )
    }
}
