//! A page's header.

use derisk_icons::FileKind;
use gpui::{
    AnyElement, App, Div, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, px,
};
use mcsapi_components_gpui::{Measure, Tokens};

use super::Frame;
use crate::glyph::Glyphs;

impl Frame {
    /// The title of a page that shows a file: the icon of its type and its
    /// `name`.
    #[must_use]
    pub fn file_title(cx: &App, glyphs: &Glyphs, name: &str) -> Div {
        let ink = Tokens::get(cx).foreground;
        let name_of_it = div().min_w_0().overflow_hidden().child(name.to_owned());
        div()
            .flex()
            .items_center()
            .gap(Measure::space(8.0))
            .child(glyphs.file(FileKind::Named(name), 22.0, ink))
            .child(name_of_it)
    }

    /// The page's title and the line under it, which says how the page is at
    /// the moment and not what it is for, with what acts on the whole
    /// page at its right (below it on a phone).
    #[must_use]
    pub fn header(
        cx: &App,
        phone: bool,
        title: impl IntoElement,
        description: impl Into<SharedString>,
        actions: Vec<AnyElement>,
    ) -> Div {
        Self::header_over(cx, phone, title, Self::said(description), actions)
    }

    /// The [`Frame::header`] of a page that the navigation is open at. Its
    /// name is there, so the header is the line and the buttons alone.
    #[must_use]
    pub fn state(
        cx: &App,
        phone: bool,
        line: impl Into<SharedString>,
        actions: Vec<AnyElement>,
    ) -> Div {
        let line = Self::said(line);
        if line.is_none() && actions.is_empty() {
            return div().hidden();
        }
        Self::sides(phone, Self::under(cx, line), actions)
    }

    fn said(line: impl Into<SharedString>) -> Option<AnyElement> {
        let line = line.into();
        let shown = !line.is_empty();
        shown.then(|| div().overflow_hidden().child(line).into_any_element())
    }

    fn under(cx: &App, line: Option<AnyElement>) -> Option<Div> {
        let ink = Tokens::get(cx).foreground;
        line.map(|line| {
            div()
                .text_size(Measure::text(13.0))
                .text_color(ink)
                .child(line)
        })
    }

    /// [`Frame::header`] over a line that is more than its words, such as a
    /// name with a mark beside it.
    #[must_use]
    pub fn header_over(
        cx: &App,
        phone: bool,
        title: impl IntoElement,
        under: Option<AnyElement>,
        actions: Vec<AnyElement>,
    ) -> Div {
        let title = div()
            .text_size(Measure::text(22.0))
            .font_weight(FontWeight::SEMIBOLD)
            .overflow_hidden()
            .child(title);
        let text = [Some(title), Self::under(cx, under)];
        Self::sides(phone, text.into_iter().flatten(), actions)
    }

    /// The texts of a header with its buttons at their right, or under them
    /// on a phone.
    fn sides(phone: bool, texts: impl IntoIterator<Item = Div>, actions: Vec<AnyElement>) -> Div {
        // Narrower than this beside the title, the buttons go under it.
        let text = div()
            .flex_1()
            .min_w(px(if phone { 0.0 } else { 220.0 }))
            .flex()
            .flex_col()
            .gap(px(2.0))
            .children(texts);
        let buttons = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(Measure::space(8.0))
            .children(actions);
        let row = div().flex().child(text).child(buttons);
        if phone {
            row.flex_col().gap(Measure::space(10.0))
        } else {
            row.flex_wrap().items_center().gap(Measure::space(12.0))
        }
    }
}
