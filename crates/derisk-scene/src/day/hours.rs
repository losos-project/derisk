//! The light at each hour of a day and the night after it.

use crate::{Along, Brand, Colour, Flow, Moment, Room};

/// One part of the room that the light colours.
#[derive(Clone, Copy, Debug)]
pub enum Part {
    /// The wall behind the words.
    Wall,
    /// The sky, high up.
    High,
    /// The sky by the hills.
    Low,
    /// The hills.
    Hills,
    /// The desk.
    Desk,
}

/// An hour that colours are kept for; the ones between are mixed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Hour {
    Morning,
    Noon,
    Afternoon,
    Dusk,
    Late,
    Night,
}

impl Hour {
    /// The hours of a day and the morning after it, with their minutes. The
    /// night is there twice, for it to last.
    const DAY: [(f32, Self); 8] = [
        (545.0, Self::Morning),
        (780.0, Self::Noon),
        (990.0, Self::Afternoon),
        (1140.0, Self::Dusk),
        (1250.0, Self::Late),
        (1330.0, Self::Night),
        (1840.0, Self::Night),
        (1985.0, Self::Morning),
    ];

    /// The two hours `minute` is between, and how far it is on to the second.
    pub fn around(minute: f32) -> (Self, Self, f32) {
        let next = Self::DAY
            .iter()
            .position(|(at, _)| *at >= minute)
            .unwrap_or(Self::DAY.len() - 1)
            .max(1);
        let ((from, a), (to, b)) = (Self::DAY[next - 1], Self::DAY[next]);
        (a, b, Along::ramp(minute, from, to))
    }

    /// The minute at a moment: the system installs overnight, and is set up
    /// the day after.
    pub fn minute(moment: &Moment) -> f32 {
        let pages = match moment.flow {
            Flow::Install => [1000.0, 1030.0, 1170.0, 1210.0, 1260.0, 1330.0, 1985.0],
            Flow::Setup => [560.0, 640.0, 720.0, 800.0, 880.0, 930.0, 1010.0],
        };
        Along::table(&pages, moment.at)
    }

    /// The colour of `part` at `minute`.
    pub fn light(part: Part, minute: f32) -> Colour {
        let (a, b, t) = Self::around(minute);
        a.shade(part).mix(b.shade(part), t)
    }

    /// The colour of `part` at this hour.
    pub fn shade(self, part: Part) -> Colour {
        use Brand::{Accent, Ground, Ink, Line, Stripe, Sunk};
        let shades = match part {
            Part::Wall => [
                Ink.to(Stripe, 0.3),
                Ink.to(Stripe, 0.12),
                Ink.to(Stripe, 0.6),
                Ground.to(Accent, 0.46),
                Ground.to(Accent, 0.18),
                Ground.colour(),
            ],
            Part::High => [
                Accent.colour(),
                Accent.to(Stripe, 0.4),
                Accent.colour(),
                Ground.to(Accent, 0.42),
                Sunk.colour(),
                Ground.colour(),
            ],
            Part::Low => [
                Ink.colour(),
                Ink.to(Stripe, 0.4),
                Ink.to(Stripe, 0.2),
                Stripe.colour(),
                Ground.to(Accent, 0.4),
                Sunk.colour(),
            ],
            Part::Hills => [
                Accent.to(Ground, 0.12),
                Accent.to(Ground, 0.05),
                Accent.to(Ground, 0.2),
                Ground.to(Accent, 0.36),
                Ground.to(Accent, 0.2),
                Ground.to(Accent, 0.08),
            ],
            Part::Desk => [
                Line.to(Accent, 0.3),
                Line.to(Accent, 0.4),
                Line.to(Accent, 0.25),
                Line.colour(),
                Sunk.to(Line, 0.7),
                Sunk.colour(),
            ],
        };
        shades[self as usize]
    }

    /// How dark it is out, 0 to 1.
    pub fn dark(self) -> f32 {
        match self {
            Self::Morning | Self::Noon | Self::Afternoon => 0.0,
            Self::Dusk => 0.1,
            Self::Late => 0.7,
            Self::Night => 1.0,
        }
    }
}

/// Where the room stands in the window: its own units are 900 by 760.
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    /// The room's left edge.
    pub x: f32,
    /// Its top.
    pub y: f32,
    /// How large one of its units is.
    pub scale: f32,
}

impl Stand {
    pub fn new(room: Room) -> Self {
        let scale = (room.w * 0.62 / 900.0).min((room.h - 20.0) / 760.0);
        Self {
            x: room.w * 1.015 - 900.0 * scale,
            y: room.h - 760.0 * scale,
            scale,
        }
    }

    /// A place in the room, in the window.
    pub fn at(self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.scale, self.y + y * self.scale)
    }
}
