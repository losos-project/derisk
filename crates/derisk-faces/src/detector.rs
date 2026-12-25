//! The detector itself, and the faces it finds.

use std::sync::Mutex;

use derisk_nearest::Nearest;
use libfacedetection_sys as ffi;

use crate::Bgr;

/// The library keeps its weights in globals it fills on the first call and
/// is not safe to enter twice at once: every call goes through this lock.
static LIBRARY: Mutex<()> = Mutex::new(());

/// A rectangle in the image, in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    /// Left edge.
    pub x: i32,
    /// Top edge.
    pub y: i32,
    /// Width.
    pub width: i32,
    /// Height.
    pub height: i32,
}

/// One face the detector found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Face {
    /// How sure it is, 0–100.
    pub confidence: u8,
    /// Where the face is.
    pub rect: Rect,
    /// The eyes, the nose and the corners of the mouth, as (x, y).
    pub landmarks: [(i32, i32); 5],
}

/// The buffer the library writes its results to: an `int` count, then a
/// fixed stride of `short`s a face. `u32`s, so it is aligned for both.
const RESULT_WORDS: usize = ffi::FACEDETECTION_RESULT_BUFFER_SIZE as usize / 4;
const STRIDE: usize = ffi::FACEDETECTION_RESULT_STRIDE_SHORTS as usize;

/// libfacedetection's face detector, with the buffers it works in.
pub struct Detector {
    /// [`RESULT_WORDS`] of them.
    results: Box<[u32]>,
    /// The library takes the image through a mutable pointer, so it reads a
    /// copy of the caller's rather than a cast of a shared borrow.
    image: Vec<u8>,
}

impl Default for Detector {
    fn default() -> Self {
        Self::new()
    }
}

impl Detector {
    /// A detector. The library's weights are filled on the first search.
    #[must_use]
    pub fn new() -> Self {
        Self {
            results: vec![0; RESULT_WORDS].into_boxed_slice(),
            image: Vec::new(),
        }
    }

    /// The faces in `image`, most of them at least `min_confidence` sure,
    /// as the library ranks them.
    pub fn detect(
        &mut self,
        image: &Bgr<'_>,
        min_confidence: u8,
    ) -> impl Iterator<Item = Face> + '_ {
        self.image.clear();
        self.image.extend_from_slice(image.data);
        let count = {
            let _library = LIBRARY
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            // SAFETY: the result buffer is FACEDETECTION_RESULT_BUFFER_SIZE
            // bytes, aligned for the int and shorts written into it; the
            // image is our own copy, `stride * (height - 1) + width * 3`
            // bytes at least (checked by Bgr::new), and the dimensions fit
            // in an int. The lock keeps any other call out of the library's
            // globals until this one returns.
            let found = unsafe {
                ffi::facedetect_cnn(
                    self.results.as_mut_ptr().cast(),
                    self.image.as_mut_ptr(),
                    image.width.nearest(),
                    image.height.nearest(),
                    image.stride.nearest(),
                )
            };
            if found.is_null() {
                0
            } else {
                // The count is the buffer's first word, where `found` points.
                let count = usize::try_from(self.results[0].cast_signed());
                count
                    .unwrap_or(0)
                    .min(ffi::FACEDETECTION_RESULT_MAX_FACES as usize)
            }
        };
        let results: &[u32] = &self.results[1..];
        (0..count)
            .map(move |i| face(results, i))
            .filter(move |f| f.confidence >= min_confidence)
    }
}

/// The `i`th face in the results after the count, `STRIDE` shorts each, in
/// the machine's byte order.
fn face(results: &[u32], i: usize) -> Face {
    let short = |n: usize| {
        let at = i * STRIDE + n;
        let word = results[at / 2].to_ne_bytes();
        let half = if at.is_multiple_of(2) {
            [word[0], word[1]]
        } else {
            [word[2], word[3]]
        };
        i32::from(i16::from_ne_bytes(half))
    };
    let mut landmarks = [(0, 0); 5];
    for (k, point) in landmarks.iter_mut().enumerate() {
        *point = (short(5 + 2 * k), short(6 + 2 * k));
    }
    Face {
        confidence: short(0).clamp(0, 100).nearest(),
        rect: Rect {
            x: short(1),
            y: short(2),
            width: short(3),
            height: short(4),
        },
        landmarks,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blank_picture_has_no_faces() {
        let data = vec![128; 160 * 120 * 3];
        let image = Bgr::new(&data, 160, 120, 160 * 3).unwrap();
        assert_eq!(Detector::new().detect(&image, 0).count(), 0);
    }

    #[test]
    fn results_are_read_as_the_library_writes_them() {
        let mut results = vec![0u32; STRIDE];
        let shorts: [i16; 15] = [97, 10, 20, 30, 40, 1, 2, 3, 4, 5, 6, 7, 8, 9, -1];
        for (n, s) in shorts.iter().enumerate() {
            let mut word = results[n / 2].to_ne_bytes();
            let at = (n % 2) * 2;
            word[at..at + 2].copy_from_slice(&s.to_ne_bytes());
            results[n / 2] = u32::from_ne_bytes(word);
        }
        let face = face(&results, 0);
        assert_eq!(face.confidence, 97);
        assert_eq!(
            face.rect,
            Rect {
                x: 10,
                y: 20,
                width: 30,
                height: 40
            }
        );
        assert_eq!(face.landmarks[0], (1, 2));
        assert_eq!(face.landmarks[4], (9, -1));
    }
}
