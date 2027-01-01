//! What a menu is drawn with: the desktop theme's popup colours.

use gpui::{App, Hsla, Pixels};
use mcsapi_components_gpui::Tokens;

/// A menu's colours.
#[derive(Clone, Copy)]
pub struct MenuLook {
    /// The popup's fill.
    pub fill: Hsla,
    /// Its outline, and the separators.
    pub line: Hsla,
    /// A row's text.
    pub ink: Hsla,
    /// A row's shortcut, and a disabled row.
    pub weak: Hsla,
    /// The row under the pointer.
    pub hover: Hsla,
    /// The text of the row under the pointer.
    pub hover_ink: Hsla,
    /// The corners of its rows, and of the popup.
    pub corners: [Pixels; 2],
}

impl MenuLook {
    /// The colours of the desktop theme, as the menus inside apps have them.
    pub fn of(cx: &App) -> Self {
        let t = Tokens::get(cx);
        Self {
            fill: t.card,
            line: t.border,
            ink: t.foreground,
            weak: t.muted_foreground,
            hover: t.hover,
            hover_ink: t.foreground,
            corners: [t.radius, t.card_radius()],
        }
    }
}
