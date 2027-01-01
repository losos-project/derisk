//! The component colours for words on a scene's ground.

use derisk_scene::{Brand, Colour};
use gpui::{Hsla, px, transparent_black};
use mcsapi_components_gpui::{Measure, Tokens};

use super::paint::Painter;

/// What a page is written on.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Ground {
    /// Something light, so the words are dark.
    Light,
    /// Something dark, so they are light.
    Dark,
    /// A sheet of paper, with nothing round about it.
    Paper,
}

impl Ground {
    /// The kind of ground `colour` is.
    pub fn of(colour: Colour) -> Self {
        if colour.is_light() {
            Self::Light
        } else {
            Self::Dark
        }
    }

    /// The colours to draw with on it. Fields and lists let the ground
    /// through, so they fit whatever shade it has.
    pub fn tokens(self) -> Tokens {
        let of = |brand: Brand| Painter::colour(brand.colour());
        let (night, ink) = (of(Brand::Ground), of(Brand::Ink));
        let dark = self == Self::Dark;
        let (words, behind) = if dark { (ink, night) } else { (night, ink) };
        let field: Hsla = match self {
            Self::Dark => night.opacity(0.42),
            Self::Light => of(Brand::White).opacity(0.42),
            Self::Paper => of(Brand::White).opacity(0.5),
        };
        Tokens {
            background: behind,
            foreground: words,
            card: field,
            muted: words.opacity(0.16),
            muted_foreground: words.opacity(0.74),
            primary: if dark { of(Brand::Accent) } else { night },
            primary_foreground: if dark { night } else { ink },
            secondary: words.opacity(0.10),
            hover: words.opacity(0.10),
            destructive: Painter::colour(Brand::Rose.to(Brand::Ground, 0.2)),
            destructive_foreground: of(Brand::White),
            border: words.opacity(0.30),
            ring: if dark { of(Brand::Stripe) } else { night },
            overlay: transparent_black(),
            field,
            radius: px(if self == Self::Paper { 0.0 } else { 8.0 }),
            density: Measure::density(),
        }
    }
}
