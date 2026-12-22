//! The open sea of the front page's first screen. The salmon comes closer to
//! the coast with every page, and leaves a wake while the work goes on.

use crate::{
    Along, Brand, Colour, Fish, Flow, Frame, Moment, Piece, Room, Scene, Stop, random::Random,
    upriver::Land,
};

/// The look.
pub struct OpenWater;

impl OpenWater {
    /// How far the swell drifts by from page to page.
    const DRIFT: f32 = 90.0;
    /// Where the salmon is on each page, in the window's size.
    const X: [f32; 7] = [0.76, 0.70, 0.80, 0.68, 0.79, 0.50, 0.82];
    const Y: [f32; 7] = [0.52, 0.42, 0.55, 0.60, 0.40, 0.74, 0.32];
    /// Where its nose points, in quarter turns.
    const TURN: [f32; 7] = [1.12, 0.45, -0.35, 0.30, -0.55, -0.12, -0.62];

    fn salmon(room: Room, moment: &Moment) -> Fish {
        let at = |table: &[f32; 7]| Along::table(table, moment.at);
        let turn = at(&Self::TURN) + 0.05 * moment.sway(48);
        let (x, y) = if moment.working() {
            Self::course(room, moment.worked())
        } else {
            (at(&Self::X) * room.w, at(&Self::Y) * room.h)
        };
        let ahead = Self::course(room, (moment.worked() + 0.02).min(1.0));
        let angle = if moment.working() && moment.worked() < 0.97 {
            (ahead.1 - y).atan2(ahead.0 - x)
        } else {
            turn * std::f32::consts::FRAC_PI_2
        };
        Fish {
            at: (x, y + 6.0 * moment.sway(32)),
            length: room.scaled(390.0),
            angle,
            shadow: true,
        }
    }

    /// The way it swims while the work goes on, `t` of it.
    fn course(room: Room, t: f32) -> (f32, f32) {
        let [from, to] = [5, 6].map(|i| (Self::X[i] * room.w, Self::Y[i] * room.h));
        let bend = (t * std::f32::consts::TAU).sin() * room.h * 0.09;
        (
            Along::mix(from.0, to.0, t),
            Along::mix(from.1, to.1, t) + bend,
        )
    }

    fn swell(w: f32, h: f32, seed: u64) -> String {
        let mut rnd = Random::new(seed);
        let waves = Land::swell(w, h, 0.0, &mut rnd);
        Room::svg_of(w, h, &waves)
    }

    /// Where the words are, for the swell to be faint behind them, and the
    /// rest of the window.
    fn halves(room: Room) -> [Frame; 2] {
        let words = if room.is_narrow() {
            room.w
        } else {
            room.stage().x
        };
        [
            Frame::new(0.0, 0.0, words, room.h),
            Frame::new(words, 0.0, room.w - words, room.h),
        ]
    }

    /// The coast that comes into sight once the work is over.
    fn coast(room: Room) -> String {
        let mut rnd = Random::new(11);
        room.svg(&Land::beach(room.w, room.h * 0.9, room.h, &mut rnd))
    }

    /// Roe for the pages: hatched once a page is behind.
    fn roe(room: Room, moment: &Moment, pieces: &mut Vec<Piece>) {
        let (y, mut x) = (room.h - room.gutter() * 0.8, room.gutter() + 11.0);
        for page in 0..=Stop::Asked as u8 {
            let near = (1.0 - (moment.at - f32::from(page)).abs()).max(0.0);
            let past = Along::ramp(moment.at, f32::from(page) - 1.0, f32::from(page));
            let radius = 6.0 + 5.0 * near;
            let shell = Brand::Rose.to(Brand::Ground, 0.62 * (1.0 - past));
            pieces.push(Piece::disc((x, y), radius, shell, 1.0));
            let shine = (x - radius * 0.35, y - radius * 0.35);
            let light = Brand::Ink.colour();
            pieces.push(Piece::disc(shine, radius * 0.27, light, 0.25 + 0.75 * past));
            x += 30.0;
        }
    }
}

impl Scene for OpenWater {
    fn ground(&self, moment: &Moment) -> Colour {
        let [from, to] = match moment.flow {
            Flow::Install => [0.10, 0.22],
            Flow::Setup => [0.22, 0.36],
        };
        let near = moment.at / Stop::Done.at();
        Brand::Ground.to(Brand::Accent, Along::mix(from, to, near))
    }

    fn pieces(&self, room: Room, moment: &Moment) -> Vec<Piece> {
        let mut pieces = vec![Piece::fill(room.frame(), self.ground(moment))];
        for (layer, seed) in [(1.0, 7_u64), (1.7, 23)] {
            let w = room.w + Self::DRIFT * layer * Stop::Done.at();
            let frame = Frame::new(-moment.at * Self::DRIFT * layer, 0.0, w, room.h);
            let sway = 5.0 * layer * moment.sway(64);
            let [words, open] = Self::halves(room);
            for (half, opacity) in [(words, 0.3), (open, 1.0)] {
                let swell = Piece::picture(
                    format!("swell-{seed}-{}", room.name()),
                    frame.moved(-half.x, sway),
                    opacity / layer,
                    move || Self::swell(w, room.h, seed),
                );
                pieces.push(Piece::Within(half, vec![swell]));
            }
        }
        let landed = Along::step(moment.at, 5.7, 6.0);
        if landed > 0.0 && moment.flow == Flow::Setup {
            let frame = room.frame().moved(0.0, (1.0 - landed) * room.h * 0.3);
            pieces.push(Piece::picture(
                format!("coast-{}", room.name()),
                frame,
                landed,
                move || Self::coast(room),
            ));
        }
        if moment.at > Stop::Working.at() {
            let points = (0..=60).map(|i| f32::from(i as u8) / 60.0 * moment.worked());
            pieces.push(Piece::Line {
                points: points.map(|t| Self::course(room, t)).collect(),
                width: 3.0,
                colour: Brand::White.colour(),
                opacity: 0.55,
            });
        }
        if !room.is_narrow() {
            pieces.push(Piece::Fish(Self::salmon(room, moment)));
        }
        Self::roe(room, moment, &mut pieces);
        pieces
    }
}
