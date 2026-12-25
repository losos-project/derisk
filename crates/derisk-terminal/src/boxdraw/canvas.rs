//! The cell the lines and blocks are drawn on.

use derisk_nearest::Nearest;

use crate::font::{Cell, Raster};

/// A cell-sized alpha canvas.
pub(super) struct Canvas {
    pub(super) width: u16,
    pub(super) height: u16,
    alpha: Vec<u8>,
}

impl Canvas {
    pub(super) fn new(width: u16, height: u16) -> Self {
        Self {
            width,
            height,
            alpha: vec![0; usize::from(width) * usize::from(height)],
        }
    }

    /// Fills `x0..x1` × `y0..y1`, clipped to the canvas, with `a`.
    pub(super) fn fill(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, a: u8) {
        let (width, height) = (usize::from(self.width), usize::from(self.height));
        for y in height.min(y0.nearest())..height.min(y1.nearest()) {
            for x in width.min(x0.nearest())..width.min(x1.nearest()) {
                self.alpha[y * width + x] = a;
            }
        }
    }

    pub(super) fn raster(self, cell: Cell) -> Raster {
        Raster {
            left: 0,
            top: cell.baseline,
            width: self.width.into(),
            height: self.height.into(),
            alpha: self.alpha,
        }
    }
}
