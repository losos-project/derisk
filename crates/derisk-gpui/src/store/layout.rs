//! How pages are laid out: columns of tiles, the column a page scrolls in,
//! and the names that open things.

use gpui::{
    App as Cx, Div, ElementId, FontWeight, InteractiveElement as _, ParentElement, SharedString,
    Stateful, StatefulInteractiveElement as _, Styled, Window, div, px,
};
use mcsapi_components_gpui::Tokens;

use super::Store;
use crate::frame::Width;

impl Store {
    /// `count` apps, in words.
    pub(super) fn apps(count: usize) -> String {
        match count {
            1 => "1 app".to_owned(),
            n => format!("{n} apps"),
        }
    }

    /// The space between tiles.
    pub(super) const GAP: f32 = 10.0;

    /// How many tiles at least `least` pixels wide, up to `most`, fit in a
    /// row of the page, and how wide each then is.
    pub(super) fn columns(window: &Window, phone: bool, least: f32, most: u8) -> (usize, f32) {
        let (side, beside) = if phone { (12.0, 0.0) } else { (32.0, 220.0) };
        let width = (f32::from(window.viewport_size().width) - beside - 2.0 * side)
            .min(Width::Wide.pixels())
            .max(least);
        let mut columns: u8 = 1;
        while columns < most
            && (f32::from(columns) + 1.0) * (least + Self::GAP) - Self::GAP <= width
        {
            columns += 1;
        }
        let tile = (width - Self::GAP * (f32::from(columns) - 1.0)) / f32::from(columns);
        (usize::from(columns), tile)
    }

    /// The column a page scrolls in.
    pub(super) fn scroller(id: impl Into<ElementId>) -> Stateful<Div> {
        div()
            .id(id)
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .overflow_y_scroll()
    }

    /// A name that opens something, in the accent.
    pub(super) fn link(
        cx: &Cx,
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
    ) -> Stateful<Div> {
        div()
            .id(id)
            .cursor_pointer()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(Tokens::get(cx).primary)
            .child(text.into())
    }

    /// An element ID made of `parts`.
    pub(super) fn key(parts: &[&str]) -> SharedString {
        parts.join("-").into()
    }
}
