//! The on-screen keyboard, drawn by GPUI inside the session's compositor.
//!
//! The session knows which key the finger is on and what it types; this only
//! draws, so nothing typed waits for a picture.

mod render;
mod view;

pub use view::OskView;

use crate::overlay::Pace;

/// What is shown.
#[derive(Clone, Debug, PartialEq)]
pub struct Board {
    /// Another number each time the keyboard comes up.
    pub opening: u64,
    /// How large it is.
    pub size: (f32, f32),
    /// How fast a typed key cools.
    pub pace: Pace,
    /// The strip of words over the keys.
    pub words: Vec<Word>,
    /// The keys.
    pub caps: Vec<Cap>,
}

/// Where something is, from the keyboard's corner.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    /// From the left.
    pub left: f32,
    /// From the top.
    pub top: f32,
    /// How wide it is.
    pub width: f32,
    /// How tall it is.
    pub height: f32,
}

/// One of the suggested words.
#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    /// Its cell.
    pub place: Place,
    /// The word, if there is one for this cell.
    pub text: Option<String>,
    /// Whether the finger is on it.
    pub held: bool,
}

/// A key.
#[derive(Clone, Debug, PartialEq)]
pub struct Cap {
    /// Tells it from the others, whatever it shows.
    pub name: String,
    /// Where it is, without the gaps between keys.
    pub place: Place,
    /// What is on it.
    pub face: Face,
    /// How it is filled.
    pub fill: Fill,
    /// How often it was typed: once more makes it glow.
    pub typed: u64,
}

/// What is on a key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Face {
    /// The character it types.
    Letter(String),
    /// What it does.
    Label(String),
    /// The symbolic icon with this name.
    Icon(&'static str),
}

/// How a key is filled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fill {
    /// A key that types.
    #[default]
    Plain,
    /// One that does something else.
    Other,
    /// The finger is on it.
    Held,
    /// Shift for one letter.
    Shift,
    /// Caps Lock, which reads stronger.
    Lock,
}
