//! Colours, text size, motion, blur and panel opacity.

use mcsapi_canvas::Color32;

use super::ThemeId;

/// Light or dark shell colors.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ColorScheme {
    /// Dark surfaces with light text (the mcsapi default).
    #[default]
    Dark,
    /// Light surfaces with dark text.
    Light,
}

/// Highlight color for active controls and the focused workspace.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Accent {
    /// Teal, the mcsapi default and the LosOS web interface's accent.
    #[default]
    Teal,
    /// Lime, the default before mcsapi took the web interface's look.
    Lime,
    /// Sky blue.
    Sky,
    /// Violet.
    Violet,
    /// Rose.
    Rose,
    /// Amber.
    Amber,
}

impl Accent {
    /// Every accent, in display order.
    pub const ALL: [Self; 6] = [
        Self::Teal,
        Self::Lime,
        Self::Sky,
        Self::Violet,
        Self::Rose,
        Self::Amber,
    ];

    /// The accent's color, from the theming engine's built-in accents.
    #[must_use]
    pub fn spec_color(self) -> mcsapi_theme::Color {
        // Every name in `enum_text!` (text.rs) is one of mcsapi_theme::ACCENTS.
        mcsapi_theme::accent(self.as_str()).unwrap_or(mcsapi_theme::ACCENTS[0].1)
    }

    /// The accent's color.
    #[must_use]
    pub fn color(self) -> Color32 {
        self.spec_color().into()
    }
}

/// How opaque each shell panel is, in percent (20–100). Below 100 the
/// blurred desktop shows through.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PanelOpacity {
    /// The top bar.
    pub top_bar: u8,
    /// The overview backdrop.
    pub overview: u8,
    /// The Snap Assist picker.
    pub snap_assist: u8,
}

/// Appearance preferences.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Appearance {
    /// The theme; when automatic, `scheme` and `accent` pick a built-in one.
    pub theme: ThemeId,
    /// Light or dark colors.
    pub scheme: ColorScheme,
    /// Highlight color.
    pub accent: Accent,
    /// Interface text scale, from 0.75 to 2.0.
    pub text_scale: f32,
    /// Replace motion with cross-fades.
    pub reduce_motion: bool,
    /// Run motion faster the longer the person has used the desktop (see
    /// [`crate::familiarity`]).
    pub settle_motion: bool,
    /// Background blur under translucent panels, 0 (off) to 10.
    pub blur: u8,
    /// Panel opacity.
    pub panels: PanelOpacity,
}
