//! The picture the library reads.

use std::ffi::c_int;

/// What a picture cannot be read as.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ImageError {
    /// Width or height is zero, or too big for the library's `int`s.
    #[error("a {width}×{height} image cannot be searched")]
    Size {
        /// The width given.
        width: u32,
        /// The height given.
        height: u32,
    },
    /// The rows are shorter than three bytes a pixel, or the data ends
    /// before the last row does.
    #[error("{len} bytes do not hold {height} rows of {stride} bytes")]
    Short {
        /// The data's length.
        len: usize,
        /// The row stride given.
        stride: usize,
        /// The height given.
        height: u32,
    },
}

/// An 8-bit BGR image, row after row, each `stride` bytes apart.
#[derive(Clone, Copy, Debug)]
pub struct Bgr<'a> {
    pub(crate) data: &'a [u8],
    pub(crate) width: c_int,
    pub(crate) height: c_int,
    pub(crate) stride: c_int,
}

impl<'a> Bgr<'a> {
    /// `data` as a BGR image of that size with rows `stride` bytes apart.
    ///
    /// # Errors
    ///
    /// When a side is 0, the image is too big for the library (over about 67
    /// million pixels), or `data` is too short.
    pub fn new(data: &'a [u8], width: u32, height: u32, stride: usize) -> Result<Self, ImageError> {
        let (true, Ok(w), Ok(h), Ok(step)) = (
            Self::layers_fit(width, height),
            c_int::try_from(width),
            c_int::try_from(height),
            c_int::try_from(stride),
        ) else {
            return Err(ImageError::Size { width, height });
        };
        let row = width as usize * 3;
        let needed = stride
            .checked_mul(height as usize - 1)
            .and_then(|n| n.checked_add(row));
        if stride < row || needed.is_none_or(|n| data.len() < n) {
            return Err(ImageError::Short {
                len: data.len(),
                stride,
                height,
            });
        }
        Ok(Self {
            data,
            width: w,
            height: h,
            stride: step,
        })
    }

    /// Whether the library's layers have sizes an `int` holds. The first is
    /// the largest: both sides rounded up to 32 and halved, 128 bytes for
    /// each point, and the library multiplies those as `int`s.
    fn layers_fit(width: u32, height: u32) -> bool {
        let points = |side: u32| u64::from(side.div_ceil(32)) * 16;
        let bytes = points(width)
            .checked_mul(points(height))
            .and_then(|n| n.checked_mul(128));
        bytes.is_some_and(|n| n > 0 && c_int::try_from(n).is_ok())
    }

    /// Its width in pixels.
    #[must_use]
    pub fn width(&self) -> u32 {
        self.width.cast_unsigned()
    }

    /// Its height in pixels.
    #[must_use]
    pub fn height(&self) -> u32 {
        self.height.cast_unsigned()
    }
}

#[cfg(test)]
mod tests;
