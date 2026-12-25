//! The country the river crosses: coast lines, swell and what grows.

use std::fmt::Write as _;

use derisk_nearest::Nearest;

use crate::{Brand, Colour, random::Random};

/// The land along one stretch.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Land {
    /// The open sea.
    Sea,
    /// Behind the beach.
    Shore,
    /// Open country.
    Meadow,
    /// Bare rock, with a mountain on it.
    Rock,
    /// Forest at night.
    Wood,
    /// The same, as it gets light.
    Dawn,
}

/// Something that stands on the land.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Plant {
    Spruce,
    Bush,
    Stone,
}

/// How often the first plant grows rather than the second, and each with the
/// colours of its lit and its dark side.
type Growth = (f32, [(Plant, Colour, Colour); 2]);

impl Land {
    /// The ground's colour.
    pub fn colour(self) -> Colour {
        match self {
            Self::Sea => Brand::Ground.to(Brand::Accent, 0.16),
            Self::Shore => Brand::Ink.to(Brand::Accent, 0.5),
            Self::Meadow => Brand::Ink.to(Brand::Accent, 0.36),
            Self::Rock => Brand::Sunk.colour(),
            Self::Wood => Brand::Ground.to(Brand::Accent, 0.13),
            Self::Dawn => Brand::Ink.to(Brand::Stripe, 0.45),
        }
    }

    /// What grows here, if anything does.
    fn growth(self) -> Option<Growth> {
        let both =
            |plant, lit: Colour, shade: f32| (plant, lit, lit.mix(Brand::Ground.colour(), shade));
        let (ink, ground, accent) = (Brand::Ink, Brand::Ground, Brand::Accent);
        Some(match self {
            Self::Sea | Self::Rock => return None,
            Self::Shore => (
                0.7,
                [
                    both(Plant::Bush, accent.to(ground, 0.12), 0.22),
                    both(Plant::Stone, ink.to(accent, 0.12), 0.12),
                ],
            ),
            Self::Meadow => (
                0.4,
                [
                    both(Plant::Bush, accent.to(ink, 0.18), 0.22),
                    both(Plant::Spruce, accent.to(ground, 0.34), 0.22),
                ],
            ),
            Self::Wood => (
                0.86,
                [
                    both(Plant::Spruce, ground.to(accent, 0.36), 0.22),
                    both(Plant::Stone, Brand::Line.to(accent, 0.18), 0.22),
                ],
            ),
            Self::Dawn => (
                0.7,
                [
                    both(Plant::Spruce, accent.to(ground, 0.2), 0.22),
                    both(Plant::Stone, ink.to(Brand::Stripe, 0.25), 0.14),
                ],
            ),
        })
    }

    /// One plant with its foot at `x`, `y`, or nothing where nothing grows.
    pub fn plant(self, x: f32, y: f32, size: f32, rnd: &mut Random) -> String {
        let Some((often, [usual, other])) = self.growth() else {
            return String::new();
        };
        let (plant, lit, dark) = if rnd.next() < often { usual } else { other };
        plant.svg(x, y, size, lit, dark)
    }

    /// A coast: a wavy line across the page at `y`, open at both ends.
    pub fn coast(width: f32, y: f32, height: f32, rnd: &mut Random) -> String {
        let count = (width / 130.0).ceil();
        let w = width / count;
        let mut d = format!("M0 {y}");
        let waves: u32 = count.nearest();
        for i in 0..waves {
            let up = if i % 2 == 0 { 1.0 } else { -1.0 };
            let rise = up * height * rnd.between(0.6, 1.4);
            let _ = write!(d, "q{} {rise} {w} 0", w / 2.0);
        }
        d
    }

    /// Shallows, sand and the shore behind them, from `y` down to `foot`.
    pub fn beach(width: f32, y: f32, foot: f32, rnd: &mut Random) -> String {
        let sand = Brand::Ink.to(Brand::Stripe, 0.2);
        let shallows = Brand::Stripe.colour();
        let mut svg = String::new();
        for (lower, height, colour) in [
            (-26.0, 40.0, shallows),
            (0.0, 40.0, sand),
            (56.0, 30.0, Self::Shore.colour()),
        ] {
            let line = Self::coast(width, y + lower, height, rnd);
            let _ = write!(svg, r#"<path d="{line}V{foot}H0Z" fill="{colour}"/>"#);
        }
        svg
    }

    /// Swell on the open sea above `bottom`.
    pub fn swell(width: f32, bottom: f32, words: f32, rnd: &mut Random) -> String {
        let count: u32 = (width * bottom / 26000.0).nearest();
        let mut svg = String::new();
        for _ in 0..count {
            let (x, y) = (rnd.next() * width, bottom * rnd.between(0.05, 0.93));
            let (length, opacity) = (rnd.between(24.0, 70.0), rnd.between(0.12, 0.34));
            let opacity = if x < words { opacity * 0.3 } else { opacity };
            let _ = write!(
                svg,
                r#"<path d="M{x} {y}q{} -9 {} 0t{} 0" fill="none" stroke="{}" stroke-width="2.5" stroke-linecap="round" opacity="{opacity}"/>"#,
                length / 4.0,
                length / 2.0,
                length / 2.0,
                Brand::Stripe,
            );
        }
        svg
    }
}

impl Plant {
    fn svg(self, x: f32, y: f32, size: f32, lit: Colour, dark: Colour) -> String {
        let ground = Brand::Ground;
        let shapes = match self {
            Self::Spruce => format!(
                r#"<path d="M4 8l34 14-30 6z" fill="{ground}" opacity=".16"/><rect x="-3" width="6" height="12" fill="{ground}"/><path d="M0-62L20-26H10L25-4H-25L-10-26H-20Z" fill="{lit}"/><path d="M0-62L20-26H10L25-4H0Z" fill="{dark}"/>"#
            ),
            Self::Bush => format!(
                r#"<ellipse cx="12" cy="8" rx="30" ry="8" fill="{ground}" opacity=".16"/><path d="M-26 4c-10-14 2-28 14-24 4-16 28-14 28 0 14-4 20 14 10 24z" fill="{lit}"/><path d="M2 4c12-2 14-14 14-24 14-4 20 14 10 24z" fill="{dark}"/>"#
            ),
            Self::Stone => format!(
                r#"<path d="M-24 6l8-22 18-8 20 12 4 18z" fill="{lit}"/><path d="M2-24l20 12 4 18H6z" fill="{dark}"/>"#
            ),
        };
        format!(r#"<g transform="translate({x} {y}) scale({size})">{shapes}</g>"#)
    }
}
