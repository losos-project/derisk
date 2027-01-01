//! The app's pages: a sidebar, or a row of tabs on a phone.

use gpui::{
    AnyElement, App, Div, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement, Stateful, Styled, div, prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::{ScrollArea, Tokens};

use super::Frame;

impl Frame {
    /// The pages down the left, or across the top on a phone. `entries` come
    /// from [`Frame::nav_entry`], and `title` says what the first of them have
    /// in common. It is never the app's name, which the top bar shows.
    #[must_use]
    pub fn navigation(
        cx: &App,
        phone: bool,
        title: Option<&str>,
        entries: Vec<AnyElement>,
    ) -> AnyElement {
        let t = Tokens::get(cx);
        if phone {
            return ScrollArea::across("navigation-tabs")
                .bar_outside(3.0)
                .gap(px(4.0))
                .px(px(8.0))
                .py(px(6.0))
                .border_b_1()
                .border_color(t.border)
                .children(entries)
                .into_any_element();
        }
        let list = ScrollArea::down("navigation-list")
            .gap(px(2.0))
            .p(px(12.0))
            .children(title.map(|title| Self::heading_of_pages(cx, title)))
            .children(entries);
        div()
            .flex_none()
            .w(px(220.0))
            .h_full()
            .flex()
            .border_r_1()
            .border_color(t.border)
            .child(list)
            .into_any_element()
    }

    /// What the pages after it have in common, among the entries of
    /// [`Frame::navigation`].
    #[must_use]
    pub fn nav_heading(cx: &App, title: &str) -> AnyElement {
        let heading = Self::heading_of_pages(cx, title).pt(px(12.0));
        heading.into_any_element()
    }

    /// `entries` apart from those before them in [`Frame::navigation`]: under
    /// `title`, or behind a line on a phone, whose tabs have no room for one.
    /// Nothing when there are none.
    #[must_use]
    pub fn nav_group(
        cx: &App,
        phone: bool,
        title: &str,
        mut entries: Vec<AnyElement>,
    ) -> Vec<AnyElement> {
        if entries.is_empty() {
            return entries;
        }
        let start = if phone {
            let line = div().flex_none().w(px(1.0)).my(px(4.0));
            line.bg(Tokens::get(cx).border).into_any_element()
        } else {
            Self::nav_heading(cx, title)
        };
        entries.insert(0, start);
        entries
    }

    fn heading_of_pages(cx: &App, title: &str) -> Div {
        div()
            .flex_none()
            .px(px(10.0))
            .pb(px(6.0))
            .text_size(px(12.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(Tokens::get(cx).foreground)
            .child(title.to_owned())
    }

    /// One page in the navigation, with `icon` from [`Glyphs::entry`], filled
    /// with the accent's tint while open and the hover colour under the
    /// pointer. Add `on_click` to it.
    ///
    /// [`Glyphs::entry`]: crate::glyph::Glyphs::entry
    #[must_use]
    pub fn nav_entry(
        cx: &App,
        id: impl Into<ElementId>,
        icon: AnyElement,
        label: &str,
        open: bool,
    ) -> Stateful<Div> {
        Self::nav_item(cx, id, open)
            .child(icon)
            // A name too long for the sidebar goes on in a second line.
            .child(div().min_w_0().child(label.to_owned()))
    }

    /// [`Frame::nav_entry`] without its icon and text, for an entry that draws
    /// its own, such as a machine with the colour of its label beside it.
    #[must_use]
    pub fn nav_item(cx: &App, id: impl Into<ElementId>, open: bool) -> Stateful<Div> {
        let t = Tokens::get(cx);
        let hover = t.hover;
        div()
            .id(id)
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.0))
            .px(px(10.0))
            .py(px(6.0))
            .rounded(t.radius)
            .cursor_pointer()
            .when_else(
                open,
                |entry| entry.bg(Self::tint(t.primary)),
                move |entry| entry.hover(move |style| style.bg(hover)),
            )
    }
}
