//! The pictures of what the palette found.

use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, img, px};

use super::{Icon, PaletteView};
use crate::bar::look::Look;

impl PaletteView {
    /// Apps show their own icon in color, as in the top bar; every other row
    /// is an action with a symbolic one.
    pub(super) fn icon(&self, icon: &Icon, look: &Look) -> AnyElement {
        let tile = || {
            div()
                .size(px(20.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(5.0))
        };
        match icon {
            Icon::File(file) => img(std::path::PathBuf::from(file))
                .size(px(20.0))
                .into_any_element(),
            Icon::Glyph(glyph) => tile()
                .text_size(px(16.0))
                .child(glyph.clone())
                .into_any_element(),
            Icon::Initial(initial) => tile()
                .bg(look.accent)
                .text_size(px(12.0))
                .text_color(look.fill)
                .child(initial.clone())
                .into_any_element(),
            Icon::Action(name) => self.glyphs.show(name, 16.0, look.ink),
        }
    }
}
