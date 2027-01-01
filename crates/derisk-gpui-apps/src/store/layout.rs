//! How pages are laid out: columns of tiles, the column a page scrolls in,
//! and the names that open things.

use derisk_words::t;
use gpui::{
    App as Cx, Div, ElementId, FontWeight, InteractiveElement as _, ParentElement, SharedString,
    Stateful, Styled, Window, div,
};
use mcsapi_components_gpui::{Measure, ScrollArea, Tokens};

use super::Store;
use derisk_gpui_kit::frame::{Frame, Width};

impl Store {
    /// `count` apps, in words.
    pub(super) fn apps(count: usize) -> String {
        match count {
            1 => t!("1 app").to_owned(),
            n => t!("%{n} apps", n),
        }
    }

    /// The least height of a page's tiles: under it the page scrolls too.
    pub(super) const LIST: f32 = 90.0;

    /// The space between tiles.
    pub(super) fn gap() -> f32 {
        Measure::space(10.0).into()
    }

    /// How many tiles at least `least` pixels wide fit in a row of the page,
    /// and how wide each then is.
    pub(super) fn columns(window: &Window, phone: bool, least: f32) -> (usize, f32) {
        let (side, beside) = if phone {
            (12.0, 0.0)
        } else {
            (32.0, Frame::sidebar().into())
        };
        let side = f32::from(Measure::space(side));
        let width = (f32::from(window.viewport_size().width) - beside - 2.0 * side)
            .min(Width::Wide.pixels())
            .max(least);
        let mut columns: u8 = 1;
        while columns < u8::MAX
            && (f32::from(columns) + 1.0) * (least + Self::gap()) - Self::gap() <= width
        {
            columns += 1;
        }
        let tile = (width - Self::gap() * (f32::from(columns) - 1.0)) / f32::from(columns);
        (usize::from(columns), tile)
    }

    /// The column a page scrolls in.
    pub(super) fn scroller(id: impl Into<ElementId>) -> ScrollArea {
        Frame::column(id)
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
