//! Colours, text size, motion, blur and panel opacity.

use derisk_branding::Branding;
use mcsapi_canvas::Color32;

use super::{Rgb, ThemeId};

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
    /// The one the system brings ([`derisk_branding`]), or teal.
    #[default]
    System,
    /// Teal, the mcsapi default and the LosOS web interface's accent.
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
    /// Every accent derisk brings itself, in display order.
    const OWN: [Self; 6] = [
        Self::Teal,
        Self::Lime,
        Self::Sky,
        Self::Violet,
        Self::Rose,
        Self::Amber,
    ];

    /// The accents to choose from, in display order: the system's first,
    /// where it brings one.
    pub fn offered() -> impl Iterator<Item = Self> {
        let system = Self::of_system().map(|_| Self::System);
        system.into_iter().chain(Self::OWN)
    }

    /// The one of [`Accent::offered`] this is.
    #[must_use]
    pub fn chosen(self) -> Self {
        match self {
            Self::System if Self::of_system().is_none() => Self::Teal,
            accent => accent,
        }
    }

    fn of_system() -> Option<Rgb> {
        Branding::system().accent().and_then(Rgb::parse)
    }

    /// The accent's color: the system's, or one of the theming engine's
    /// built-in accents.
    #[must_use]
    pub fn spec_color(self) -> mcsapi_theme::Color {
        if let Self::System = self
            && let Some(Rgb(r, g, b)) = Self::of_system()
        {
            return mcsapi_theme::Color::rgb(r, g, b);
        }
        // Every other name in `enum_text!` (text.rs) is one of
        // mcsapi_theme::ACCENTS.
        mcsapi_theme::accent(self.chosen().as_str()).unwrap_or(mcsapi_theme::ACCENTS[0].1)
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
