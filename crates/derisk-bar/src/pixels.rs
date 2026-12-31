//! A picture as raw pixels.

mod colours;
mod shape;
mod trim;

use serde::{Deserialize, Serialize};

/// A picture as raw pixels, one `[r, g, b, a]` per pixel, row by row.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Pixels {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// `width * height * 4` bytes, straight (not premultiplied) alpha.
    pub rgba: Vec<u8>,
}

impl Pixels {
    /// Wraps RGBA bytes, rejecting a length that does not match the size.
    #[must_use]
    pub fn from_rgba(width: u32, height: u32, rgba: Vec<u8>) -> Option<Self> {
        (rgba.len() as u64 == u64::from(width) * u64::from(height) * 4).then_some(Self {
            width,
            height,
            rgba,
        })
    }

    /// Converts `StatusNotifierItem` `IconPixmap` data (ARGB32, network byte order).
    #[must_use]
    pub fn from_argb32_be(width: u32, height: u32, argb: &[u8]) -> Option<Self> {
        let pixels = argb.as_chunks::<4>().0.iter();
        let rgba = pixels.flat_map(|&[a, r, g, b]| [r, g, b, a]).collect();
        Self::from_rgba(width, height, rgba).filter(|_| argb.len().is_multiple_of(4))
    }

    /// Its pixels, row by row.
    fn pixels(&self) -> impl Iterator<Item = [u8; 4]> + Clone {
        self.rgba.as_chunks::<4>().0.iter().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_has_as_many_bytes_as_its_size_takes() {
        assert!(Pixels::from_rgba(2, 2, vec![0; 3]).is_none());
        assert!(Pixels::from_argb32_be(1, 1, &[1, 2, 3, 4, 5]).is_none());
        let sent = Pixels::from_argb32_be(1, 1, &[1, 2, 3, 4]).unwrap();
        assert_eq!(sent.rgba, [2, 3, 4, 1]);
    }
}
