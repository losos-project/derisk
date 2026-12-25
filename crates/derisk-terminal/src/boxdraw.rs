//! Box-drawing and block characters, drawn to the cell instead of taken
//! from the font.
//!
//! A font's `─` is as wide as its advance, which is not the cell once the
//! advance is rounded to whole pixels, and its `│` is as tall as its em box,
//! not the line: from the font, boxes and TUI borders come out dashed. Drawn
//! here they meet their neighbours exactly at any size, as in every modern
//! terminal. Diagonals and arcs' curves are left to the font; rounded
//! corners are drawn square.

mod arms;
mod blocks;
mod canvas;
mod lines;

use canvas::Canvas;

use crate::font::{Cell, Raster};

/// `c` drawn to fill `cell`, if it is a line or block character drawn here.
#[must_use]
pub fn raster(c: char, cell: Cell) -> Option<Raster> {
    let mut canvas = Canvas::new(cell.width, cell.height);
    match arms::arms(c) {
        Some(arms) => lines::draw(&mut canvas, arms, cell),
        None => blocks::draw(&mut canvas, c)?,
    }
    Some(canvas.raster(cell))
}

#[cfg(test)]
mod tests {
    use super::*;

    const CELL: Cell = Cell {
        width: 7,
        height: 15,
        baseline: 11,
        underline: 2,
        stroke: 1,
    };

    fn at(r: &Raster, x: u32, y: u32) -> u8 {
        r.alpha[(y * r.width + x) as usize]
    }

    #[test]
    fn lines_reach_every_edge_they_name() {
        let h = raster('─', CELL).unwrap();
        assert!(
            (0..7).all(|x| at(&h, x, 7) == 255),
            "a horizontal line spans the cell"
        );
        let v = raster('│', CELL).unwrap();
        assert!(
            (0..15).all(|y| at(&v, 3, y) == 255),
            "a vertical line spans the line"
        );
        let corner = raster('┌', CELL).unwrap();
        assert_eq!(at(&corner, 6, 7), 255);
        assert_eq!(at(&corner, 3, 14), 255);
        assert_eq!(at(&corner, 0, 7), 0, "nothing to the left");
        assert_eq!(at(&corner, 3, 0), 0, "nothing above");
    }

    #[test]
    fn blocks_fill_their_part() {
        let lower = raster('▄', CELL).unwrap();
        assert_eq!(at(&lower, 0, 14), 255);
        assert_eq!(at(&lower, 0, 0), 0);
        let full = raster('█', CELL).unwrap();
        assert!(full.alpha.iter().all(|&a| a == 255));
        let quadrant = raster('▘', CELL).unwrap();
        assert_eq!((at(&quadrant, 0, 0), at(&quadrant, 6, 14)), (255, 0));
        assert_eq!(raster('a', CELL), None);
        assert_eq!(raster('╱', CELL), None, "diagonals come from the font");
    }
}
