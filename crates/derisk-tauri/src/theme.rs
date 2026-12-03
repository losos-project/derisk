//! The theme tokens the frontend draws with, read from derisk's settings.

use derisk_gpui::ThemeWatch;
use mcsapi_components::Tokens;
use mcsapi_ui::egui::Color32;
use serde::{Deserialize, Serialize};

/// Every colour and radius a frontend needs to draw with derisk's theme.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeTokens {
    /// The page behind everything.
    pub background: String,
    /// Ordinary text.
    pub foreground: String,
    /// The page's cards and panels.
    pub card: String,
    /// Faint text and fills.
    pub muted: String,
    /// Text that sits beside ordinary text.
    pub muted_foreground: String,
    /// The accent, for choices and primary buttons.
    pub primary: String,
    /// Text and icons on the accent.
    pub primary_foreground: String,
    /// A quieter accent.
    pub secondary: String,
    /// The fill under the pointer.
    pub hover: String,
    /// What a dangerous action is drawn in.
    pub destructive: String,
    /// Text and icons on a dangerous action.
    pub destructive_foreground: String,
    /// Lines around cards and fields.
    pub border: String,
    /// The outline around a focused control.
    pub ring: String,
    /// The dimmed layer behind a dialog.
    pub overlay: String,
    /// The fill of a text field.
    pub field: String,
    /// The corner radius, in pixels.
    pub radius: u8,
}

/// The tokens for the theme the settings choose now.
pub fn tokens() -> ThemeTokens {
    let mut watch = ThemeWatch::default();
    let theme = watch.theme();
    from_tokens(&Tokens::from_spec(&theme))
}

/// The frontend form of `tokens`.
fn from_tokens(tokens: &Tokens) -> ThemeTokens {
    ThemeTokens {
        background: css(tokens.background),
        foreground: css(tokens.foreground),
        card: css(tokens.card),
        muted: css(tokens.muted),
        muted_foreground: css(tokens.muted_foreground),
        primary: css(tokens.primary),
        primary_foreground: css(tokens.primary_foreground),
        secondary: css(tokens.secondary),
        hover: css(tokens.hover),
        destructive: css(tokens.destructive),
        destructive_foreground: css(tokens.destructive_foreground),
        border: css(tokens.border),
        ring: css(tokens.ring),
        overlay: css(tokens.overlay),
        field: css(tokens.field),
        radius: u8::try_from(tokens.radius).unwrap_or_default(),
    }
}

/// `color` as a CSS `#rrggbbaa` string.
fn css(color: Color32) -> String {
    let [red, green, blue, alpha] = color.to_srgba_unmultiplied();
    format!("#{red:02x}{green:02x}{blue:02x}{alpha:02x}")
}
