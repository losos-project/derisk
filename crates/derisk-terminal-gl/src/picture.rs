//! What to draw, as plain slices, and whether their lengths are right.

use std::ops::Range;

use crate::DrawError;

/// One rectangle. Left, top, width and height in the window's pixels; the
/// same four of its glyph in the atlas; red, green and blue from 0 to 1; and
/// 1 for a solid rectangle or 0 for a glyph.
pub type Instance = [f32; 12];

/// Glyphs, one byte of coverage for each pixel.
#[derive(Clone, Debug)]
pub struct Atlas<'a> {
    /// Pixels in a row.
    pub width: u32,
    /// Rows.
    pub height: u32,
    /// `width * height` bytes, row by row.
    pub pixels: &'a [u8],
    /// The rows changed since the last picture. All of them are sent to the
    /// GPU when the size is new or the last picture was not drawn.
    pub changed: Option<Range<u32>>,
}

/// One frame.
#[derive(Clone, Debug)]
pub struct Picture<'a> {
    /// The window's width in pixels.
    pub width: u32,
    /// The window's height in pixels.
    pub height: u32,
    /// Red, green and blue from 0 to 1, behind everything.
    pub clear: [f32; 3],
    /// Drawn in this order, each over the ones before it.
    pub instances: &'a [Instance],
    /// What the glyphs are read from.
    pub atlas: Atlas<'a>,
}

impl Atlas<'_> {
    /// The bytes of the changed rows, once every length was found right.
    pub(crate) fn changed_bytes(&self) -> Result<Option<&[u8]>, DrawError> {
        let at = |row: u32| (row as usize).checked_mul(self.width as usize);
        if at(self.height) != Some(self.pixels.len()) {
            return Err(DrawError::Atlas {
                len: self.pixels.len(),
                width: self.width,
                height: self.height,
            });
        }
        let Some(Range { start, end }) = self.changed else {
            return Ok(None);
        };
        // The height too, as every row of an atlas with no width is empty.
        match (at(start), at(end)) {
            (Some(from), Some(to)) if end <= self.height => self.pixels.get(from..to),
            _ => None,
        }
        .map(Some)
        .ok_or(DrawError::Rows { start, end })
    }
}

#[cfg(test)]
mod tests;
