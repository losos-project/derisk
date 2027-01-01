//! The frame every derisk app is drawn in, as GPUI elements: the page, its
//! header, what it shows, and what is being done or went wrong.
//! What acts on a page is in the app's menus. Every colour, radius and size
//! comes from the component tokens, so a theme restyles every app along with
//! the desktop.

mod actions;
mod cards;
mod header;
mod navigation;
mod orders;
mod page;
mod rows;
mod tool;

use gpui::{App, Div, FontWeight, ParentElement, SharedString, Styled, Window, div, px};
use mcsapi_components_gpui::{HanFonts, Measure, Tokens};

pub use page::Page;

use crate::theme::DesktopTheme;

/// How wide a page's column may grow, or where a window counts as a phone.
#[derive(Clone, Copy, Debug)]
pub enum Width {
    /// Below this a page is laid out for a phone: tighter margins.
    Phone,
    /// A column of rows: wider is hard to read across.
    Column,
    /// A page of tables or tiles, which gain from the room.
    Wide,
}

impl Width {
    /// The width in pixels.
    #[must_use]
    pub const fn pixels(self) -> f32 {
        match self {
            Self::Phone => 600.0,
            Self::Column => 760.0,
            Self::Wide => 1180.0,
        }
    }
}

/// Namespace of the frame's building blocks, each a function of the theme.
#[derive(Clone, Copy, Debug)]
pub struct Frame;

impl Frame {
    /// Whether `window` is as narrow as a phone's.
    #[must_use]
    pub fn is_phone(window: &Window) -> bool {
        window.viewport_size().width < px(Width::Phone.pixels())
    }

    /// The root of an app's window: the theme's background, text colour,
    /// font and size, filling the window.
    #[must_use]
    pub fn root(cx: &App) -> Div {
        let t = Tokens::get(cx);
        let fonts = cx
            .try_global::<DesktopTheme>()
            .map_or_default(|theme| theme.0.fonts.clone());
        let root = div()
            .size_full()
            .flex()
            .flex_col()
            .bg(t.background)
            .text_color(t.foreground)
            .font_family(fonts.sans.clone())
            .text_size(px(fonts.size))
            .line_height(Measure::leading());
        HanFonts::apply(root, cx)
    }

    /// The theme's monospace family and size, for code.
    #[must_use]
    pub fn monospace(cx: &App) -> (SharedString, f32) {
        let fonts = cx
            .try_global::<DesktopTheme>()
            .map_or_default(|theme| theme.0.fonts.clone());
        (fonts.monospace.into(), fonts.monospace_size)
    }

    /// A line smaller than the page's text, in its colour: how something is
    /// at the moment, or what went wrong. None explains a control, as its
    /// label does that.
    #[must_use]
    pub fn note(cx: &App, text: impl Into<SharedString>) -> Div {
        div()
            .text_size(Measure::text(13.0))
            .text_color(Tokens::get(cx).foreground)
            .child(text.into())
    }

    /// What an app says about itself. No other text is gray, except what is
    /// disabled and the hint in an empty field.
    #[must_use]
    pub fn about_app(cx: &App, text: impl Into<SharedString>) -> Div {
        Self::note(cx, text).text_color(Tokens::get(cx).muted_foreground)
    }

    /// A heading inside a page, over one part of it.
    #[must_use]
    pub fn subheading(cx: &App, text: impl Into<SharedString>) -> Div {
        div()
            .flex_none()
            .pt(Measure::space(12.0))
            .text_size(Measure::text(13.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(Tokens::get(cx).foreground)
            .child(text.into())
    }

    /// What a page shows while it has nothing to: `title`, and under it
    /// `text` where there is more to say, such as an error.
    #[must_use]
    pub fn empty(cx: &App, title: impl Into<SharedString>, text: impl Into<SharedString>) -> Div {
        let text = text.into();
        div()
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(Measure::space(4.0))
            .p(Measure::space(24.0))
            .child(div().font_weight(FontWeight::SEMIBOLD).child(title.into()))
            .children((!text.is_empty()).then(|| Self::note(cx, text)))
    }
}
