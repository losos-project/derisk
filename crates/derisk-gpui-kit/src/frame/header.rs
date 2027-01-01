//! A page's header.

use derisk_icons::FileKind;
use gpui::{
    AnyElement, App, Div, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, px,
};
use mcsapi_components_gpui::Tokens;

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
            .gap(px(8.0))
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
        let description = description.into();
        let under = (!description.is_empty()).then(|| {
            div()
                .overflow_hidden()
                .child(description)
                .into_any_element()
        });
        Self::header_over(cx, phone, title, under, actions)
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
        let t = Tokens::get(cx);
        // Narrower than this beside the title, the buttons go under it.
        let text = div()
            .flex_1()
            .min_w(px(if phone { 0.0 } else { 220.0 }))
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(
                div()
                    .text_size(px(22.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .overflow_hidden()
                    .child(title),
            )
            .children(under.map(|under| {
                div()
                    .text_size(px(13.0))
                    .text_color(t.foreground)
                    .child(under)
            }));
        let buttons = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .children(actions);
        if phone {
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(text)
                .child(buttons)
        } else {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(12.0))
                .child(text)
                .child(buttons)
        }
    }
}
