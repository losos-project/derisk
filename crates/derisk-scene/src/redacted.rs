//! The router's log of the front page: a sheet of paper on water. All of it
//! is words, which the view writes; this is the water, and the paper's place.

use crate::{Along, Brand, Colour, Flow, Moment, Piece, Room, Scene, Stop};

/// The look.
pub struct Redacted;

impl Scene for Redacted {
    fn ground(&self, moment: &Moment) -> Colour {
        let deep = match moment.flow {
            Flow::Install => 0.0,
            Flow::Setup => 0.28,
        };
        let done = 0.2 * Along::ramp(moment.at, Stop::Working.at(), Stop::Done.at());
        Brand::Accent.to(Brand::Stripe, deep + done)
    }

    fn pieces(&self, room: Room, moment: &Moment) -> Vec<Piece> {
        vec![Piece::fill(room.frame(), self.ground(moment))]
    }
}
