//! The looks there are to choose from.

use crate::{
    Colour, Moment, Piece, Room, apart::Apart, day::Day, ladder::Ladder, open_water::OpenWater,
    redacted::Redacted, upriver::Upriver,
};

/// A picture for every moment of both flows.
pub trait Scene {
    /// The colour behind the words, which says whether they are dark.
    fn ground(&self, moment: &Moment) -> Colour;

    /// Everything to paint, from the back to the front.
    fn pieces(&self, room: Room, moment: &Moment) -> Vec<Piece>;
}

/// One way to draw the installer and the setup.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Look {
    /// The open sea, and the salmon in it.
    #[default]
    OpenWater,
    /// A map of the river, a stretch for each page.
    Upriver,
    /// The computer as sheets, laid one on the other.
    Apart,
    /// A desk by a window: installed overnight, set up by day.
    Day,
    /// A sentence with gaps, filled in and then blacked out.
    Redacted,
    /// A fish ladder, a pool for each page.
    Ladder,
}

impl Look {
    /// All of them.
    pub const ALL: [Self; 6] = [
        Self::OpenWater,
        Self::Upriver,
        Self::Apart,
        Self::Day,
        Self::Redacted,
        Self::Ladder,
    ];

    /// The one a day of the year calls for. On 19 December, when the first
    /// batch of the Epstein files came out in 2025, much of it blacked out, it is
    /// the redacted one.
    #[must_use]
    pub fn on(month: u8, day: u8) -> Self {
        match (month, day) {
            (12, 19) => Self::Redacted,
            _ => Self::default(),
        }
    }

    /// The name it is chosen by.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::OpenWater => "open-water",
            Self::Upriver => "upriver",
            Self::Apart => "taken-apart",
            Self::Day => "one-day",
            Self::Redacted => "redacted",
            Self::Ladder => "fish-ladder",
        }
    }

    /// The one called `name`.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|look| look.name() == name)
    }

    /// What it draws.
    #[must_use]
    pub fn scene(self) -> &'static dyn Scene {
        match self {
            Self::OpenWater => &OpenWater,
            Self::Upriver => &Upriver,
            Self::Apart => &Apart,
            Self::Day => &Day,
            Self::Redacted => &Redacted,
            Self::Ladder => &Ladder,
        }
    }

    /// Who took the salmon's photograph, where the salmon is in the picture.
    #[must_use]
    pub fn credit(self) -> Option<&'static str> {
        (!matches!(self, Self::Apart | Self::Redacted)).then_some("Salmon photo: NOAA Fisheries")
    }

    /// Whether its pages are written on a sheet of paper beside a sentence,
    /// rather than on the ground itself.
    #[must_use]
    pub fn has_paper(self) -> bool {
        self == Self::Redacted
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Brand, Flow};

    /// Every page of both flows, and halfway to each next one.
    fn moments() -> impl Iterator<Item = Moment> {
        [Flow::Install, Flow::Setup].into_iter().flat_map(|flow| {
            (0..=12_u8).map(move |half| Moment {
                flow,
                at: f32::from(half) / 2.0,
                beat: u32::from(half) * 7,
                failed: half == 11,
            })
        })
    }

    fn pictures(pieces: &[Piece], found: &mut Vec<(String, String)>) {
        for piece in pieces {
            match piece {
                Piece::Picture { name, draw, .. } => found.push((name.clone(), draw())),
                Piece::Within(_, inside) => pictures(inside, found),
                _ => {}
            }
        }
    }

    /// WCAG's relative luminance.
    fn luminance(colour: Colour) -> f32 {
        let linear = |v: f32| ((v / 255.0 + 0.055) / 1.055).powf(2.4);
        0.2126 * linear(colour.r) + 0.7152 * linear(colour.g) + 0.0722 * linear(colour.b)
    }

    #[test]
    fn looks_are_found_by_name() {
        for look in Look::ALL {
            assert_eq!(Look::named(look.name()), Some(look));
        }
        assert_eq!(Look::named("plain"), None);
    }

    #[test]
    fn one_day_a_year_is_redacted() {
        assert_eq!(Look::on(12, 19), Look::Redacted);
        for (month, day) in [(12, 18), (12, 20), (11, 19), (2, 27)] {
            assert_eq!(Look::on(month, day), Look::OpenWater);
        }
    }

    #[test]
    fn a_picture_is_always_the_same_one_under_its_name() {
        for look in Look::ALL {
            for room in [Room::new(1280.0, 800.0), Room::new(420.0, 800.0)] {
                let mut found = Vec::new();
                for moment in moments() {
                    let pieces = look.scene().pieces(room, &moment);
                    assert!(!pieces.is_empty(), "{look:?} draws nothing");
                    pictures(&pieces, &mut found);
                }
                found.sort();
                for pair in found.windows(2) {
                    let [(name, svg), (next, other)] = pair else {
                        continue;
                    };
                    assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>"));
                    assert!(!svg.contains("NaN") && !svg.contains("inf"), "{name}");
                    assert!(name != next || svg == other, "{look:?}: two are {name}");
                }
            }
        }
    }

    #[test]
    fn words_stand_out_from_the_ground_on_every_page() {
        for look in Look::ALL {
            for moment in moments().filter(|moment| moment.at.fract() == 0.0) {
                let ground = look.scene().ground(&moment);
                let words = if ground.is_light() {
                    Brand::Ground
                } else {
                    Brand::Ink
                };
                let (a, b) = (luminance(ground), luminance(words.colour()));
                let contrast = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                assert!(contrast > 7.0, "{look:?} at {moment:?}: {contrast}");
            }
        }
    }
}
