//! The brand's colours, and every other shade as two of them mixed.

use std::fmt;

use derisk_nearest::Nearest;

/// An opaque sRGB colour. It prints as `#rrggbb`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colour {
    /// Red, 0 to 255.
    pub r: f32,
    /// Green, 0 to 255.
    pub g: f32,
    /// Blue, 0 to 255.
    pub b: f32,
}

impl Colour {
    /// The colour `t` of the way from this one to `other`.
    #[must_use]
    pub fn mix(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let on = |a: f32, b: f32| a + (b - a) * t;
        Self {
            r: on(self.r, other.r),
            g: on(self.g, other.g),
            b: on(self.b, other.b),
        }
    }

    /// Whether dark words read better than light ones on it.
    #[must_use]
    pub fn is_light(self) -> bool {
        0.299 * self.r + 0.587 * self.g + 0.114 * self.b > 106.0
    }
}

impl fmt::Display for Colour {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [r, g, b]: [u8; 3] = [self.r, self.g, self.b].map(|v| v.round().nearest());
        write!(f, "#{r:02x}{g:02x}{b:02x}")
    }
}

/// The brand's palette: the one the website's front page is mixed from
/// (losos-project/common, modules/branding/brand.nix), and the red of the
/// salmon's side.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Brand {
    /// The darkest: night, and words on a light ground.
    Ground,
    /// The lightest: words on a dark ground, and paper.
    Ink,
    /// Secondary words.
    Muted,
    /// Water.
    Accent,
    /// Shallow water.
    Stripe,
    /// Rock.
    Sunk,
    /// Lines, and wood in the dark.
    Line,
    /// Roe, and what is refused.
    Rose,
    /// The sun, and window frames.
    White,
}

impl Brand {
    /// The colour itself.
    #[must_use]
    pub fn colour(self) -> Colour {
        let [r, g, b] = match self {
            Self::Ground => [10.0, 14.0, 18.0],
            Self::Ink => [226.0, 232.0, 238.0],
            Self::Muted => [148.0, 162.0, 176.0],
            Self::Accent => [72.0, 179.0, 192.0],
            Self::Stripe => [123.0, 200.0, 209.0],
            Self::Sunk => [16.0, 23.0, 29.0],
            Self::Line => [33.0, 44.0, 54.0],
            Self::Rose => [181.0, 86.0, 106.0],
            Self::White => [255.0, 255.0, 255.0],
        };
        Colour { r, g, b }
    }

    /// The shade `t` of the way from this colour to `other`.
    #[must_use]
    pub fn to(self, other: Self, t: f32) -> Colour {
        self.colour().mix(other.colour(), t)
    }
}

impl fmt::Display for Brand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.colour().fmt(f)
    }
}
