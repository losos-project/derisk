//! The picture the detector reads, and making one from a webcam's frame.

use derisk_nearest::Nearest;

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
    pub(super) data: &'a [u8],
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) stride: usize,
}

impl<'a> Bgr<'a> {
    /// `data` as a BGR image of that size with rows `stride` bytes apart.
    ///
    /// # Errors
    ///
    /// When a side is 0, a number does not fit an `i32`, or `data` is too short.
    pub fn new(data: &'a [u8], width: u32, height: u32, stride: usize) -> Result<Self, ImageError> {
        let fits = |n: u32| n > 0 && i32::try_from(n).is_ok();
        if !fits(width) || !fits(height) || i32::try_from(stride).is_err() {
            return Err(ImageError::Size { width, height });
        }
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
            width,
            height,
            stride,
        })
    }

    /// Its width in pixels.
    #[must_use]
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Its height in pixels.
    #[must_use]
    pub fn height(&self) -> u32 {
        self.height
    }
}

/// Converts a YUYV (YUV 4:2:2) frame, as most webcams send, to packed BGR
/// in `out`, with BT.601's limited-range coefficients.
pub fn yuyv_to_bgr(yuyv: &[u8], width: u32, height: u32, out: &mut Vec<u8>) {
    let pixels = width as usize * height as usize;
    out.clear();
    out.reserve(pixels * 3);
    for quad in yuyv.as_chunks::<4>().0.iter().take(pixels / 2) {
        let (u, v) = (i32::from(quad[1]) - 128, i32::from(quad[3]) - 128);
        for y in [quad[0], quad[2]] {
            let c = 298 * (i32::from(y) - 16);
            out.extend::<[u8; 3]>([
                ((c + 516 * u + 128) >> 8).nearest(),
                ((c - 100 * u - 208 * v + 128) >> 8).nearest(),
                ((c + 409 * v + 128) >> 8).nearest(),
            ]);
        }
    }
}

/// Converts an 8-bit greyscale frame (an infrared camera's) to BGR in `out`.
pub fn grey_to_bgr(grey: &[u8], width: u32, height: u32, out: &mut Vec<u8>) {
    out.clear();
    out.extend(
        grey.iter()
            .take(width as usize * height as usize)
            .flat_map(|&g| [g, g, g]),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_image_must_hold_its_rows() {
        let data = vec![0; 4 * 3 * 2];
        assert!(Bgr::new(&data, 4, 2, 12).is_ok());
        assert_eq!(
            Bgr::new(&data, 4, 3, 12).unwrap_err(),
            ImageError::Short {
                len: 24,
                stride: 12,
                height: 3
            }
        );
        assert!(matches!(
            Bgr::new(&data, 4, 2, 11),
            Err(ImageError::Short { .. })
        ));
        assert!(matches!(
            Bgr::new(&data, 0, 2, 12),
            Err(ImageError::Size { .. })
        ));
    }

    #[test]
    fn webcam_frames_become_bgr() {
        let mut out = Vec::new();
        // Black, then white, in YUYV.
        yuyv_to_bgr(&[16, 128, 235, 128], 2, 1, &mut out);
        assert_eq!(out, [0, 0, 0, 255, 255, 255]);
        grey_to_bgr(&[7, 9], 2, 1, &mut out);
        assert_eq!(out, [7, 7, 7, 9, 9, 9]);
    }
}
