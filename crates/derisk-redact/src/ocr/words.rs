//! Finding the words of a screenshot.

use std::ops::Range;

use derisk_nearest::Nearest;
use rten_imageproc::{RectF, RetrievalMode, RotatedRect, find_contours};
use rten_tensor::{NdTensor, prelude::*};

use super::{Ocr, picture::Picture};

/// The size of the picture that ocrs' detection model takes. ocrs resizes
/// any larger one to this, which leaves the letters of a terminal on a
/// 1920 pixel wide screen two pixels wide.
const PIECE: (usize, usize) = (600, 800);

/// How far into a piece its edge can change what is found: a cut word looks
/// like another one.
const EDGE: usize = 24;

/// How much larger than what the model marks of a word its box is on each
/// side, and the smallest box that is a word: ocrs' own values.
const AROUND: f32 = 3.0;
const SMALLEST: f32 = 100.0;

/// Which pixels of a screenshot belong to a word.
struct Marks(NdTensor<bool, 2>);

/// One piece along a side of the picture.
#[derive(Clone, Debug, PartialEq)]
struct Part {
    /// Where the piece starts.
    start: usize,
    /// The part of the picture whose words are taken from it. No two pieces
    /// have one in common: they mark the same word a little differently, and
    /// both marks together can join two lines.
    own: Range<usize>,
}

impl Part {
    /// The pieces along a `side`, each `piece` long; the last one ends with
    /// the picture.
    fn along(side: usize, piece: usize) -> Vec<Self> {
        let last = side.saturating_sub(piece);
        let step = piece - 2 * EDGE;
        let mut parts: Vec<Self> = Vec::new();
        for i in 0..=last.div_ceil(step) {
            let start = (i * step).min(last);
            let end = if start == last {
                side
            } else {
                start + piece - EDGE
            };
            let own = parts.last().map_or(0, |before| before.own.end)..end;
            parts.push(Self { start, own });
        }
        parts
    }
}

impl Ocr {
    /// The boxes of the words in `picture`. It is searched in pieces of the
    /// model's own size, so that small text keeps its size.
    pub(super) fn words(&self, picture: &Picture) -> Result<Vec<RotatedRect>, String> {
        let mut marks = Marks(NdTensor::full([picture.height, picture.width], false));
        for y in Part::along(picture.height, PIECE.1) {
            for x in Part::along(picture.width, PIECE.0) {
                if let Some(piece) = picture.piece(x.start, y.start, PIECE.0, PIECE.1) {
                    self.mark(&mut marks, &piece.on_light(), &x, &y)?;
                }
            }
        }
        Ok(marks.boxes())
    }

    /// Marks the words of `piece`, which is the part `x` of the picture's
    /// width and `y` of its height.
    fn mark(&self, marks: &mut Marks, piece: &Picture, x: &Part, y: &Part) -> Result<(), String> {
        let input = self.engine.prepare_input(piece.source()?);
        let likely = input
            .and_then(|input| self.engine.detect_text_pixels(&input))
            .map_err(|e| e.to_string())?;
        for row in y.own.clone() {
            for column in x.own.clone() {
                if likely[[row - y.start, column - x.start]] > self.engine.detection_threshold() {
                    marks.0[[row, column]] = true;
                }
            }
        }
        Ok(())
    }
}

impl Marks {
    /// A box around each group of marked pixels. Text on a screen is level,
    /// so unlike ocrs' own boxes these are never turned.
    fn boxes(&self) -> Vec<RotatedRect> {
        let contours = find_contours(self.0.view(), RetrievalMode::External);
        let boxes = contours.iter().filter_map(|points| {
            let around = |p: &rten_imageproc::Point| {
                let (x, y): (f32, f32) = (p.x.nearest(), p.y.nearest());
                RectF::from_tlbr(y - AROUND, x - AROUND, y + 1.0 + AROUND, x + 1.0 + AROUND)
            };
            points.iter().map(around).reduce(|a, b| a.union(b))
        });
        boxes
            .filter(|b| b.width() * b.height() >= SMALLEST)
            .map(RotatedRect::from_rect)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pixel_belongs_to_one_piece_away_from_its_edge() {
        for side in [100, 600, 601, 1366, 1920, 3840] {
            let parts = Part::along(side, 600);
            let owned: Vec<usize> = parts.iter().flat_map(|p| p.own.clone()).collect();
            assert!(owned.into_iter().eq(0..side), "{side}: {parts:?}");
            for part in &parts {
                let left = part.own.start - part.start;
                let right = (part.start + 600).min(side) - part.own.end;
                assert!(left >= EDGE || part.start == 0, "{side}: {part:?}");
                assert!(right >= EDGE || part.own.end == side, "{side}: {part:?}");
            }
        }
    }
}
