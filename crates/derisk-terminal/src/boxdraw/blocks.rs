//! The block elements, U+2580 to U+259F: halves, eighths, shades and
//! quadrants.

use super::canvas::Canvas;

/// Draws `c` on the canvas, or `None` when it is not a block element.
pub(super) fn draw(canvas: &mut Canvas, c: char) -> Option<()> {
    let (w, h) = (i32::from(canvas.width), i32::from(canvas.height));
    let eighth_h = |n: i32| (h * n + 4) / 8;
    let eighth_w = |n: i32| (w * n + 4) / 8;
    let (hw, hh) = (w / 2, h / 2);
    match c {
        '▀' => canvas.fill(0, 0, w, hh, 255),
        '▁'..='█' => {
            let n = c as i32 - 0x2580;
            canvas.fill(0, h - eighth_h(n), w, h, 255);
        }
        '▉'..='▏' => {
            let n = 8 - (c as i32 - 0x2588);
            canvas.fill(0, 0, eighth_w(n), h, 255);
        }
        '▐' => canvas.fill(hw, 0, w, h, 255),
        '░' => canvas.fill(0, 0, w, h, 64),
        '▒' => canvas.fill(0, 0, w, h, 128),
        '▓' => canvas.fill(0, 0, w, h, 192),
        '▔' => canvas.fill(0, 0, w, eighth_h(1), 255),
        '▕' => canvas.fill(w - eighth_w(1), 0, w, h, 255),
        '▖'..='▟' => {
            // Quadrants: upper left, upper right, lower left, lower right.
            let quads: [u8; 10] = [
                0b0010, 0b0001, 0b1000, 0b1011, 0b1001, 0b1110, 0b1101, 0b0100, 0b0110, 0b0111,
            ];
            let q = quads[(c as u32 - 0x2596) as usize];
            if q & 0b1000 != 0 {
                canvas.fill(0, 0, hw, hh, 255);
            }
            if q & 0b0100 != 0 {
                canvas.fill(hw, 0, w, hh, 255);
            }
            if q & 0b0010 != 0 {
                canvas.fill(0, hh, hw, h, 255);
            }
            if q & 0b0001 != 0 {
                canvas.fill(hw, hh, w, h, 255);
            }
        }
        _ => return None,
    }
    Some(())
}
