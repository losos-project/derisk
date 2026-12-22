//! A fish ladder, seen from the side. The salmon leaps up a pool for every
//! page, and the last pool is a lock: the water in it rises as the work goes
//! on and lifts the salmon out at the top.

mod steps;
mod valley;
mod view;

use crate::{Along, Brand, Colour, Fish, Frame, Moment, Piece, Room, Scene, Stop};

use steps::Steps;
use view::View;

/// The look.
pub struct Ladder;

impl Ladder {
    fn water(frame: Frame, opacity: f32) -> Piece {
        Piece::Fill {
            frame,
            top: Brand::Accent.colour(),
            bottom: Brand::Ground.to(Brand::Accent, 0.62),
            radius: 0.0,
            opacity,
        }
    }

    /// The surface's bright edge.
    fn surface(frame: Frame) -> Piece {
        let edge = Frame { h: 3.0, ..frame };
        Piece::fill(edge, Brand::Stripe.to(Brand::White, 0.4))
    }

    /// Drops running down the falls between the pools.
    fn falls(steps: Steps, moment: &Moment, pieces: &mut Vec<Piece>) {
        for i in 1..Steps::lock() {
            let (pool, below) = (steps.pool(i), steps.pool(i - 1));
            for drop in 0..3_u8 {
                let late = (moment.beat % 9) as f32 / 9.0 + f32::from(drop) / 3.0;
                let y = Along::mix(pool.y + 14.0, below.y - 14.0, late.fract());
                let x = pool.x - 23.0 + 5.0 * f32::from(drop);
                pieces.push(Piece::Line {
                    points: vec![(x, y), (x, y + 13.0)],
                    width: 2.0,
                    colour: Brand::White.colour(),
                    opacity: 0.75,
                });
            }
        }
    }

    /// The gate that closes behind the salmon in the lock.
    fn gate(steps: Steps, moment: &Moment, pieces: &mut Vec<Piece>) {
        let lock = steps.pool(Steps::lock());
        let closed = Along::step(moment.at, 4.75, 5.0);
        let (from, to) = (lock.y + 5.0, steps.top() - 22.0);
        let top = Along::mix(from, to, closed);
        if closed > 0.0 {
            let gate = Frame::new(lock.x - 7.0, top, 14.0, from - top);
            pieces.push(Piece::fill(gate, Brand::Accent.to(Brand::Ground, 0.45)));
            let rail = Frame { h: 6.0, ..gate };
            pieces.push(Piece::fill(rail, Brand::Accent.colour()));
        }
    }
}

impl Scene for Ladder {
    fn ground(&self, moment: &Moment) -> Colour {
        View::sky(moment.flow)
    }

    fn pieces(&self, room: Room, moment: &Moment) -> Vec<Piece> {
        let mut pieces = vec![Piece::fill(room.frame(), self.ground(moment))];
        if room.is_narrow() {
            return pieces;
        }
        let steps = Steps { room };
        let view = View {
            steps,
            flow: moment.flow,
        };
        let name = |part: &str| format!("ladder-{part}-{:?}-{}", moment.flow, room.name());
        let whole = room.frame();
        pieces.push(Piece::picture(name("valley"), whole, 1.0, move || {
            view.valley()
        }));
        pieces.push(Piece::picture(name("stairs"), whole, 1.0, move || {
            view.stairs()
        }));
        let mut pools: Vec<Frame> = (0..Steps::lock()).map(|i| steps.pool(i)).collect();
        pools.push(steps.risen(moment));
        pieces.extend(pools.iter().map(|pool| Self::water(*pool, 1.0)));
        let (at, angle) = steps.at(moment);
        pieces.push(Piece::Fish(Fish {
            at,
            length: steps.salmon(),
            angle,
            shadow: false,
        }));
        // The water in front of it, and over the part that is under.
        pieces.extend(pools.iter().map(|pool| Self::water(*pool, 0.16)));
        pieces.extend(pools.iter().map(|pool| Self::surface(*pool)));
        Self::gate(steps, moment, &mut pieces);
        pieces.push(Piece::picture(name("walls"), whole, 1.0, move || {
            view.walls()
        }));
        Self::falls(steps, moment, &mut pieces);
        if moment.working() && !moment.failed {
            let risen = steps.risen(moment);
            pieces.push(Piece::Words {
                at: (risen.x + 14.0, risen.y - 22.0),
                size: 20.0,
                text: format!("{:.0} %", moment.worked() * 100.0),
                colour: Brand::Ink.colour(),
            });
        }
        debug_assert!(moment.at <= Stop::Done.at());
        pieces
    }
}
