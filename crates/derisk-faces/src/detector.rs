//! The faces the detector finds.

use derisk_nearest::Nearest;
use libfacedetection_sys::{Bgr, Record, Search};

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

impl From<Record> for Face {
    fn from(record: Record) -> Self {
        let short = |n: usize| i32::from(record[n]);
        Self {
            confidence: short(0).clamp(0, 100).nearest(),
            rect: Rect {
                x: short(1),
                y: short(2),
                width: short(3),
                height: short(4),
            },
            landmarks: std::array::from_fn(|k| (short(5 + 2 * k), short(6 + 2 * k))),
        }
    }
}

/// libfacedetection's face detector, with the memory it works in.
#[derive(Default)]
pub struct Detector(Search);

impl Detector {
    /// A detector. The library's weights are filled on the first search.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The faces in `image`, most of them at least `min_confidence` sure,
    /// as the library ranks them.
    pub fn detect(
        &mut self,
        image: &Bgr<'_>,
        min_confidence: u8,
    ) -> impl Iterator<Item = Face> + '_ {
        self.0
            .run(image)
            .map(Face::from)
            .filter(move |f| f.confidence >= min_confidence)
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
    fn records_are_read_as_the_library_writes_them() {
        let face = Face::from([97, 10, 20, 30, 40, 1, 2, 3, 4, 5, 6, 7, 8, 9, -1, 0]);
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
