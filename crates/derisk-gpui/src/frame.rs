//! The frame every derisk app is drawn in, as GPUI elements: the page, its
//! header, cards holding what it shows, and the bar along the bottom for what
//! acts on it. It is the look `derisk-frame` gave the egui apps, and every
//! colour, radius and size comes from the component [`Tokens`], so a theme
//! restyles every app along with the desktop.

use gpui::{
    AnyElement, App, Div, FontWeight, Hsla, IntoElement, ParentElement, SharedString, Styled,
    Window, div, px,
};
use mcsapi_components_gpui::Tokens;

use crate::run::DesktopTheme;

/// Below this a page is laid out for a phone: tighter margins.
pub const PHONE: f32 = 600.0;

/// The widest a page's column grows: rows wider than this are hard to read
/// across, so a wide window gets margins instead.
pub const COLUMN: f32 = 760.0;

/// The widest a page of tables or tiles grows ([`Page::wide`]).
pub const WIDE: f32 = 1180.0;

/// Whether `window` is as narrow as a phone's.
pub fn is_phone(window: &Window) -> bool {
    window.viewport_size().width < px(PHONE)
}

/// The root of an app's window: the theme's background, text colour, font
/// and size, filling the window.
pub fn root(cx: &App) -> Div {
    let t = Tokens::get(cx);
    let fonts = cx
        .try_global::<DesktopTheme>()
        .map(|theme| theme.0.fonts.clone())
        .unwrap_or_default();
    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(t.background)
        .text_color(t.foreground)
        .font_family(fonts.sans.clone())
        .text_size(px(fonts.size))
}

/// The theme's monospace family and size, for code.
pub fn monospace(cx: &App) -> (SharedString, f32) {
    let fonts = cx
        .try_global::<DesktopTheme>()
        .map(|theme| theme.0.fonts.clone())
        .unwrap_or_default();
    (fonts.monospace.into(), fonts.monospace_size)
}

/// The page above an app's [`action_bar`]: a column no wider than
/// [`COLUMN`] ([`WIDE`] for tables and tiles), centred, with room around it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Page {
    wide: bool,
}

impl Page {
    /// A page of rows.
    pub const fn new() -> Self {
        Self { wide: false }
    }

    /// A page of tables or tiles, which gain from the room.
    pub const fn wide(mut self) -> Self {
        self.wide = true;
        self
    }

    /// `content` laid out on the page for a window of this width.
    pub fn show(self, phone: bool, content: impl IntoElement) -> Div {
        let (side, top) = if phone { (12.0, 12.0) } else { (32.0, 28.0) };
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .items_center()
            .px(px(side))
            .pt(px(top))
            .pb(px(top))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .max_w(px(if self.wide { WIDE } else { COLUMN }))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(content),
            )
    }
}

/// The page's title and the line under it saying what it holds, with what
/// acts on the whole page at its right (below it on a phone). An empty
/// `description` leaves the line out.
pub fn header(
    cx: &App,
    phone: bool,
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
    actions: Vec<AnyElement>,
) -> Div {
    let t = Tokens::get(cx);
    let description = description.into();
    let text = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            div()
                .text_size(px(22.0))
                .font_weight(FontWeight::SEMIBOLD)
                .overflow_hidden()
                .child(title.into()),
        )
        .children((!description.is_empty()).then(|| {
            div()
                .text_size(px(13.0))
                .text_color(t.muted_foreground)
                .overflow_hidden()
                .child(description)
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
            .items_center()
            .gap(px(12.0))
            .child(text)
            .child(buttons)
    }
}

/// A card: the theme's card fill, border and corner radius.
pub fn card(cx: &App) -> Div {
    let t = Tokens::get(cx);
    div()
        .bg(t.card)
        .border_1()
        .border_color(t.border)
        .rounded(t.card_radius())
        .overflow_hidden()
}

/// A card holding `content` with a stripe of `colour` down its left edge, as
/// a machine's label or a warning marks one.
pub fn striped_card(cx: &App, colour: Hsla, content: impl IntoElement) -> Div {
    card(cx)
        .flex()
        .child(div().w(px(4.0)).flex_none().bg(colour))
        .child(div().flex_1().min_w_0().child(content))
}

/// A bar along the bottom of the app for what acts on the page: `status`
/// on the left, `buttons` from the right.
pub fn action_bar(cx: &App, status: Vec<AnyElement>, buttons: Vec<AnyElement>) -> Div {
    let t = Tokens::get(cx);
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(12.0))
        .px(px(16.0))
        .py(px(8.0))
        .bg(t.card)
        .border_t_1()
        .border_color(t.border)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(12.0))
                .overflow_hidden()
                .children(status),
        )
        .child(div().flex().items_center().gap(px(8.0)).children(buttons))
}

/// A note in the muted colour the theme gives descriptions.
pub fn note(cx: &App, text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(13.0))
        .text_color(Tokens::get(cx).muted_foreground)
        .child(text.into())
}

/// What a page shows while it has nothing to: a line in the middle saying
/// why, and what to do about it.
pub fn empty(cx: &App, title: impl Into<SharedString>, text: impl Into<SharedString>) -> Div {
    div()
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(4.0))
        .p(px(24.0))
        .child(div().font_weight(FontWeight::SEMIBOLD).child(title.into()))
        .child(note(cx, text))
}
