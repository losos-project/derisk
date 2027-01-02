//! The picture of what is asked about.

use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

/// A small picture, as plain pixels: what shows it has no file to decode.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Picture {
    width: u32,
    height: u32,
    /// Red, green, blue and opacity, a byte each, row by row.
    pixels: Vec<u8>,
}

impl Picture {
    /// One of `width` by `height`.
    #[must_use]
    pub const fn new(width: u32, height: u32, pixels: Vec<u8>) -> Self {
        Self {
            width,
            height,
            pixels,
        }
    }

    /// How wide and how high it says it is.
    #[must_use]
    pub const fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Its pixels, which may be too few for its size.
    #[must_use]
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }
}
