//! What a scene is made of: pieces painted one over the other.

use std::{fmt, sync::Arc};

use crate::Colour;

/// A place and a size, in the window's pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Frame {
    /// From the left.
    pub x: f32,
    /// From the top.
    pub y: f32,
    /// How wide.
    pub w: f32,
    /// How tall.
    pub h: f32,
}

impl Frame {
    /// The frame at `x`, `y`, `w` wide and `h` tall.
    #[must_use]
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    /// The same frame, moved.
    #[must_use]
    pub fn moved(self, x: f32, y: f32) -> Self {
        Self {
            x: self.x + x,
            y: self.y + y,
            ..self
        }
    }
}

/// Writes a picture's SVG, once, when it is first needed.
pub type Draw = Arc<dyn Fn() -> String + Send + Sync>;

/// The salmon, somewhere.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fish {
    /// Its middle.
    pub at: (f32, f32),
    /// How long it is.
    pub length: f32,
    /// Where its nose points: 0 to the right, growing clockwise, in radians.
    pub angle: f32,
    /// Whether it casts a shadow, as seen from above.
    pub shadow: bool,
}

/// One piece of a scene.
#[derive(Clone)]
pub enum Piece {
    /// A filled box.
    Fill {
        /// Where.
        frame: Frame,
        /// Its colour at the top.
        top: Colour,
        /// And at the bottom.
        bottom: Colour,
        /// How far its corners are rounded.
        radius: f32,
        /// How solid it is, 0 to 1.
        opacity: f32,
    },
    /// A picture, drawn once for each name.
    Picture {
        /// Tells it from the others, with everything it depends on.
        name: String,
        /// Where.
        frame: Frame,
        /// How solid it is, 0 to 1.
        opacity: f32,
        /// Its SVG, as large as the frame.
        draw: Draw,
    },
    /// The salmon.
    Fish(Fish),
    /// A line through points.
    Line {
        /// The points.
        points: Vec<(f32, f32)>,
        /// How thick it is.
        width: f32,
        /// Its colour.
        colour: Colour,
        /// How solid it is, 0 to 1.
        opacity: f32,
    },
    /// A few words in the display face.
    Words {
        /// Where: their left edge and the middle of their line.
        at: (f32, f32),
        /// How large.
        size: f32,
        /// What they say.
        text: String,
        /// Their colour.
        colour: Colour,
    },
    /// Pieces cut off at the edges of a frame, their places counted from it.
    Within(Frame, Vec<Piece>),
}

impl Piece {
    /// A box of one colour with square corners.
    #[must_use]
    pub fn fill(frame: Frame, colour: Colour) -> Self {
        Self::Fill {
            frame,
            top: colour,
            bottom: colour,
            radius: 0.0,
            opacity: 1.0,
        }
    }

    /// A circle around `at`.
    #[must_use]
    pub fn disc(at: (f32, f32), radius: f32, colour: Colour, opacity: f32) -> Self {
        Self::Fill {
            frame: Frame::new(at.0 - radius, at.1 - radius, radius * 2.0, radius * 2.0),
            top: colour,
            bottom: colour,
            radius,
            opacity,
        }
    }

    /// The picture `name`, whose SVG `draw` writes.
    pub fn picture(
        name: impl Into<String>,
        frame: Frame,
        opacity: f32,
        draw: impl Fn() -> String + Send + Sync + 'static,
    ) -> Self {
        Self::Picture {
            name: name.into(),
            frame,
            opacity,
            draw: Arc::new(draw),
        }
    }
}

impl fmt::Debug for Piece {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fill { frame, .. } => f.debug_tuple("Fill").field(frame).finish(),
            Self::Picture { name, frame, .. } => {
                f.debug_tuple("Picture").field(name).field(frame).finish()
            }
            Self::Fish(fish) => fish.fmt(f),
            Self::Line { points, .. } => f.debug_tuple("Line").field(&points.len()).finish(),
            Self::Words { text, .. } => f.debug_tuple("Words").field(text).finish(),
            Self::Within(frame, pieces) => {
                f.debug_tuple("Within").field(frame).field(pieces).finish()
            }
        }
    }
}
