//! The pictures behind the installer and the first-boot setup.
//!
//! They are the website's front page again: a salmon on its way upstream, a
//! desktop taken apart, a day at a desk. A [`Look`] is one of them, and its
//! [`Scene`] says for a [`Moment`] what is where, as [`Piece`]s: pictures
//! written as SVG, and what moves between them. It knows no toolkit, so
//! `derisk-gpui` only has to paint what it is told.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod apart;
mod colour;
mod curve;
mod day;
mod desktop;
mod ladder;
mod look;
mod moment;
mod open_water;
mod piece;
mod random;
mod redacted;
mod room;
mod salmon;
mod upriver;

pub use colour::{Brand, Colour};
pub use curve::Along;
pub use look::{Look, Scene};
pub use moment::{Flow, Moment, Stop};
pub use piece::{Draw, Fish, Frame, Piece};
pub use room::Room;
pub use salmon::{Pixels, Salmon};
