//! Label and value rows, app tiles and colour dots.

use std::path::PathBuf;

use gpui::{
    AnyElement, App, Div, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement,
    SharedString, Stateful, Styled, div, img, px,
};
use mcsapi_components_gpui::{ScrollArea, Tokens};

use super::Frame;

impl Frame {
    /// How far beside a page's column its scrollbar is: in its margin,
    /// which is this wide on a phone.
    pub const BESIDE: f32 = 12.0;
    /// The least height of a page's list.
    const LIST: f32 = 180.0;

    /// A card's padded body: what a page puts in a [`Frame::card`] besides a
    /// list.
    #[must_use]
    pub fn body() -> Div {
        div().flex().flex_col().gap(px(8.0)).p(px(16.0))
    }

    /// Rows of a muted label and its value, as Settings lists what a thing
    /// is.
    #[must_use]
    pub fn rows(cx: &App, rows: Vec<(&'static str, AnyElement)>) -> Div {
        let t = Tokens::get(cx);
        let rows = rows.into_iter().map(|(label, value)| {
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(
                    div()
                        .w(px(110.0))
                        .flex_none()
                        .text_color(t.muted_foreground)
                        .child(label),
                )
                .child(div().flex_1().min_w_0().child(value))
        });
        Self::body().gap(px(10.0)).children(rows)
    }

    /// A filled circle of `colour`, as a machine's label marks it.
    #[must_use]
    pub fn dot(colour: Hsla, diameter: f32) -> Div {
        div()
            .flex_none()
            .size(px(diameter))
            .rounded(px(diameter / 2.0))
            .bg(colour)
    }

    /// `rgb` as the colour a theme draws with.
    #[must_use]
    pub fn colour([r, g, b]: [u8; 3]) -> Hsla {
        gpui::rgb((u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)).into()
    }

    /// One app as a tile: its icon over its name. An app with no icon yet
    /// shows its initial. Add `on_click` to make it open the app.
    #[must_use]
    pub fn tile(
        cx: &App,
        id: impl Into<ElementId>,
        name: &str,
        icon: Option<PathBuf>,
    ) -> Stateful<Div> {
        let t = Tokens::get(cx);
        let hover = t.hover;
        let initial: String = name.chars().take(1).flat_map(char::to_uppercase).collect();
        let picture = match icon {
            Some(path) => img(path).size(px(40.0)).into_any_element(),
            None => div()
                .size(px(40.0))
                .rounded(px(20.0))
                .bg(t.field)
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(20.0))
                .text_color(t.muted_foreground)
                .child(initial)
                .into_any_element(),
        };
        div()
            .id(id)
            .w(px(96.0))
            .h(px(92.0))
            .flex_none()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(6.0))
            .pt(px(10.0))
            .px(px(4.0))
            .rounded(t.radius)
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .child(picture)
            .child(
                div()
                    .max_w_full()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .child(SharedString::from(name.to_owned())),
            )
    }

    /// The page's column of cards, scrolling when they do not fit.
    pub fn column(id: impl Into<ElementId>) -> ScrollArea {
        ScrollArea::down(id).bar_outside(Self::BESIDE).gap(px(12.0))
    }

    /// A list that scrolls by itself, in the height a [`Frame::column`]
    /// has left. It is always a few rows tall, so the column scrolls in a
    /// window too short for that. Its rows must not count for its height,
    /// so it is laid over the room.
    #[must_use]
    pub fn list(content: impl IntoElement) -> Div {
        let room = div().relative().flex_1().min_h(px(Self::LIST));
        room.child(div().absolute().inset_0().flex().flex_col().child(content))
    }

    /// What an app's page shows while the program it asks cannot be asked.
    pub fn unavailable(
        cx: &App,
        phone: bool,
        app: &'static str,
        title: &'static str,
        why: String,
    ) -> ScrollArea {
        Self::column(app)
            .child(Self::header(cx, phone, app, "", Vec::new()))
            .child(Self::card(cx).child(Self::empty(cx, title, why)))
    }
}
