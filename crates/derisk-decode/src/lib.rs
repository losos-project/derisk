//! Decodes pictures from strangers in a process that can do nothing else.
//!
//! A picture from the internet may be made to take over the program that
//! decodes it. Here another process does that: it is given the file's bytes,
//! gives up every system call but the few that decoding takes, and answers
//! with plain pixels. What it answers is checked, so the worst a picture can
//! do is look wrong.
//!
//! The process is this same program, started with [`Decoder::WORD`]. So its
//! `main` has to call [`serve`](Decoder::serve) when it gets that word.

#![deny(missing_docs)]

mod cell;
mod decoder;
mod fault;
mod pixels;

pub use decoder::Decoder;
pub use fault::Fault;
