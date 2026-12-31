//! The small pieces the window is built from: headings, notes and the rows
//! of the left column.

use derisk_gpui_kit::frame::Frame;
use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, FontWeight, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Tokens};

/// Namespace of the window's building blocks, each a function of the theme.
#[derive(Clone, Copy, Debug)]
pub(super) struct Nav;

impl Nav {
    /// A page's heading.
    pub(super) fn heading(cx: &App, text: impl Into<SharedString>) -> Div {
        div()
            .text_size(px(20.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(Tokens::get(cx).foreground)
            .child(text.into())
    }

    /// A step's or section's title.
    pub(super) fn title(cx: &App, text: impl Into<SharedString>) -> Div {
        div()
            .text_size(px(16.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(Tokens::get(cx).foreground)
            .child(text.into())
    }

    /// A title inside a title's section.
    pub(super) fn subtitle(cx: &App, text: impl Into<SharedString>) -> Div {
        div()
            .pt(px(8.0))
            .text_size(px(14.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(Tokens::get(cx).foreground)
            .child(text.into())
    }

    /// A line in the muted colour.
    pub(super) fn note(cx: &App, text: impl Into<SharedString>) -> Div {
        Frame::note(cx, text)
    }

    /// A smaller line in the muted colour.
    pub(super) fn small_note(cx: &App, text: impl Into<SharedString>) -> Div {
        div()
            .text_size(px(12.0))
            .text_color(Tokens::get(cx).muted_foreground)
            .child(text.into())
    }

    /// A label above a field.
    pub(super) fn label(cx: &App, text: impl Into<SharedString>) -> Div {
        div()
            .text_size(px(14.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(Tokens::get(cx).foreground)
            .child(text.into())
    }

    /// The start of an entry with a name and a line on what it is, straight on
    /// the page.
    pub(super) fn entry(
        cx: &App,
        name: impl Into<SharedString>,
        what: impl Into<SharedString>,
    ) -> Div {
        Frame::group()
            .pt(px(8.0))
            .child(Self::label(cx, name))
            .child(Self::small_note(cx, what))
    }

    /// Monospace text.
    pub(super) fn code(cx: &App, text: impl Into<SharedString>) -> Div {
        let (family, size) = Frame::monospace(cx);
        div()
            .font_family(family)
            .text_size(px(size))
            .text_color(Tokens::get(cx).foreground)
            .child(text.into())
    }

    /// A section of the left column: its name in capitals and a button that
    /// adds one.
    pub(super) fn section(
        cx: &App,
        title: &'static str,
        on_add: Option<impl Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
    ) -> Div {
        let t = Tokens::get(cx);
        div()
            .flex()
            .items_center()
            .justify_between()
            // Not a margin: one above the first is not scrolled past.
            .pt(px(10.0))
            .child(
                div()
                    .text_size(px(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(t.muted_foreground)
                    .child(title.to_uppercase()),
            )
            .children(on_add.map(|on_add| {
                Button::new("+")
                    .id(ElementId::Name(format!("add-{title}").into()))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(on_add)
            }))
    }

    /// A row of the left column: an icon, a title that truncates, and a
    /// short note at the end.
    pub(super) fn item(
        cx: &App,
        id: impl Into<ElementId>,
        selected: bool,
        icon: &'static str,
        text: &str,
        trailing: Option<&str>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> AnyElement {
        let t = Tokens::get(cx);
        Frame::list_row(cx, id, selected)
            .px(px(8.0))
            .gap(px(8.0))
            .rounded(t.radius)
            .on_click(on_click)
            .child(div().flex_none().text_color(t.muted_foreground).child(icon))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(text.to_owned()),
            )
            .children(trailing.map(|trailing| {
                div()
                    .flex_none()
                    .text_size(px(12.0))
                    .text_color(t.muted_foreground)
                    .child(trailing.to_owned())
            }))
            .into_any_element()
    }
}
