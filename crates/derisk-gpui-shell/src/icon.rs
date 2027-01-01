//! Pictures of apps, files and actions, which the session looks up.

use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, img, px};

use crate::bar::look::Look;
use derisk_gpui_kit::glyph::Glyphs;

/// A picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Icon {
    /// An app's own, or that of a type of file, from this file.
    File(String),
    /// The character an app without one has.
    Glyph(String),
    /// The initial of an app with neither, on a tile.
    Initial(String),
    /// The symbolic icon with this name.
    Action(String),
}

impl Icon {
    /// It at `side` pixels square. Apps and files show their own icon in
    /// color; an action has a symbolic one, in the text's.
    pub(crate) fn draw(&self, side: f32, glyphs: &Glyphs, look: &Look) -> AnyElement {
        let tile = || {
            div()
                .flex_none()
                .size(px(side))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(side / 4.0))
        };
        match self {
            Self::File(file) => img(std::path::PathBuf::from(file))
                .flex_none()
                .size(px(side))
                .into_any_element(),
            Self::Glyph(glyph) => tile()
                .text_size(px(side * 0.8))
                .child(glyph.clone())
                .into_any_element(),
            Self::Initial(initial) => tile()
                .bg(look.accent)
                .text_size(px(side * 0.6))
                .text_color(look.fill)
                .child(initial.clone())
                .into_any_element(),
            Self::Action(name) => glyphs.show(name, side, look.ink),
        }
    }
}
