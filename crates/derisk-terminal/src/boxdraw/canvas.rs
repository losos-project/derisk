//! The cell the lines and blocks are drawn on.

use crate::font::{Cell, Raster};

/// A cell-sized alpha canvas.
pub(super) struct Canvas {
    pub(super) width: u32,
    pub(super) height: u32,
    alpha: Vec<u8>,
}

impl Canvas {
    pub(super) fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            alpha: vec![0; (width * height) as usize],
        }
    }

    /// Fills `x0..x1` × `y0..y1`, clipped to the canvas, with `a`.
    pub(super) fn fill(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, a: u8) {
        let (w, h) = (self.width as i32, self.height as i32);
        for y in y0.clamp(0, h)..y1.clamp(0, h) {
            for x in x0.clamp(0, w)..x1.clamp(0, w) {
                self.alpha[(y * w + x) as usize] = a;
            }
        }
    }

    pub(super) fn raster(self, cell: Cell) -> Raster {
        Raster {
            left: 0,
            top: cell.baseline,
            width: self.width,
            height: self.height,
            alpha: self.alpha,
        }
    }
}
