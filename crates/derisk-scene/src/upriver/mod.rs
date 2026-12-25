//! A map of the river, seen from above. Every page is a stretch of it, and
//! the salmon swims on to the next one with the map scrolling under it: in
//! from the sea, past a weir and under a mountain while the system installs,
//! and up to the spring it calls home in the setup.

mod course;
mod land;
mod map;
mod works;

use derisk_nearest::Nearest;

use crate::{Along, Brand, Colour, Fish, Flow, Frame, Moment, Piece, Room, Scene, Stop};

use course::Course;
pub use land::Land;
use map::Map;
pub use works::Works;

/// The look.
pub struct Upriver;

impl Upriver {
    /// The boards of the weir.
    const BOARDS: u8 = 5;

    /// The weir across the river before the disk is erased. The middle
    /// boards lift for the salmon; the crate stays outside.
    fn weir(map: &Map, moment: &Moment, pieces: &mut Vec<Piece>) {
        let y = Map::WEIR + 0.80;
        let river = map.works.river;
        let x = map.course.x(y * map.room.h);
        let top = (y - moment.at) * map.room.h;
        if !(-90.0..map.room.h + 90.0).contains(&top) {
            return;
        }
        let span = river * 1.5;
        let board = span / f32::from(Self::BOARDS);
        let left = |i: u8| x - span / 2.0 + f32::from(i) * board;
        let bed = Frame::new(x - span / 2.0 - 34.0, top - 26.0, span + 68.0, 60.0);
        pieces.push(Piece::Fill {
            frame: bed,
            top: Brand::Ground.colour(),
            bottom: Brand::Ground.colour(),
            radius: 4.0,
            opacity: 0.2,
        });
        let open = Along::step(moment.at, Map::WEIR + 0.04, Map::WEIR + 0.24);
        for i in 0..Self::BOARDS {
            let opacity = if (1..4).contains(&i) { 1.0 - open } else { 1.0 };
            for (down, tall, colour) in [(-20.0, 34.0, Brand::Ink), (6.0, 8.0, Brand::Muted)] {
                pieces.push(Piece::Fill {
                    frame: Frame::new(left(i) + 3.0, top + down, board - 6.0, tall),
                    top: colour.colour(),
                    bottom: colour.colour(),
                    radius: 0.0,
                    opacity,
                });
            }
        }
        for i in 0..=Self::BOARDS {
            let post = Frame::new(left(i) - 7.0, top - 36.0, 14.0, 66.0);
            pieces.push(Piece::fill(post, Brand::Line.colour()));
        }
        let bump = 4.0 * moment.sway(16).abs();
        let crate_at = Frame::new(x + river * 0.6 - 24.0, top - 76.0 - bump, 48.0, 48.0);
        pieces.push(Piece::picture("crate", crate_at, 1.0, Self::crate_svg));
    }

    fn crate_svg() -> String {
        let body = format!(
            r#"<g transform="translate(24 24) rotate(6) scale(.88)"><rect x="-24" y="-24" width="48" height="48" rx="4" fill="{}"/><path d="M-24-24H24V-8H-24Z" fill="{}"/><path d="M-14 14L14-4M-14-4L14 14" stroke="{}" stroke-width="5" stroke-linecap="round"/></g>"#,
            Brand::Rose.to(Brand::Ground, 0.25),
            Brand::Rose,
            Brand::Ink
        );
        Room::svg_of(48.0, 48.0, &body)
    }
}

impl Scene for Upriver {
    fn ground(&self, moment: &Moment) -> Colour {
        // Held to the stretch the words were written for until the next
        // one is under them.
        Map::land(moment.flow, moment.at.round().nearest()).colour()
    }

    fn pieces(&self, room: Room, moment: &Moment) -> Vec<Piece> {
        let map = Map::new(room, moment.flow);
        let mut pieces = vec![Piece::fill(room.frame(), self.ground(moment))];
        let first = moment.page();
        let last = if moment.at.fract() > 0.0 {
            first + 1
        } else {
            first
        };
        for tile in first..=last {
            let drawn = map.clone();
            pieces.push(Piece::picture(
                format!("river-{:?}-{tile}-{}", moment.flow, room.name()),
                map.frame(tile, moment.at),
                1.0,
                move || drawn.tile(tile),
            ));
        }
        let y = (moment.at + Map::EYE) * room.h;
        let start = Map::EYE * room.h;
        let from = start.max(moment.at * room.h - 20.0);
        if y > from + 1.0 {
            let trail = (0..=48_u8).map(|i| {
                let y = Along::mix(from, y, f32::from(i) / 48.0);
                (map.course.x(y), y - moment.at * room.h)
            });
            pieces.push(Piece::Line {
                points: trail.collect(),
                width: 3.0,
                colour: Brand::White.colour(),
                opacity: 0.55,
            });
        }
        if moment.flow == Flow::Install {
            Self::weir(&map, moment, &mut pieces);
        }
        if !room.is_narrow() {
            let home = moment.flow == Flow::Setup && moment.at > Stop::Working.at();
            let turn = if home { 0.9 * moment.worked() } else { 0.0 };
            pieces.push(Piece::Fish(Fish {
                at: (map.course.x(y) + 3.0 * moment.sway(32), Map::EYE * room.h),
                length: map.works.river * 1.7,
                angle: map.course.angle(y, 40.0) + 0.04 * moment.sway(24) - turn * 0.2,
                shadow: true,
            }));
        }
        pieces
    }
}
