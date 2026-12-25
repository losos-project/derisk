//! The line characters, U+2500 to U+257F: each arm drawn from its edge to
//! where it meets the others.

use super::{
    arms::W::{self, D, H, L, N},
    canvas::Canvas,
};
use crate::font::Cell;

/// Draws the line character with these `arms` across the cell.
pub(super) fn draw(canvas: &mut Canvas, arms: [W; 4], cell: Cell) {
    let (w, h) = (i32::from(cell.width), i32::from(cell.height));
    let light = (w / 8).max(cell.stroke.into()).max(1);
    let thickness = |weight: W| match weight {
        N => 0,
        L | D => light,
        H => light * 2,
    };
    // Where a stroke of thickness `t` starts so it is centred across
    // `side`; a double line's two strokes sit a stroke either side.
    let centre = |side: i32, t: i32| (side - t) / 2;
    for (direction, &weight) in arms.iter().enumerate() {
        if weight == N {
            continue;
        }
        // Along the arm, the cell's extent; across it, the other.
        let vertical = direction % 2 == 0;
        let (along, across) = if vertical { (h, w) } else { (w, h) };
        // Up and left run from the edge at 0 inward; right and down
        // from the centre out to the far edge.
        let inward = direction == 0 || direction == 3;
        // The perpendicular arms on the low and high side across this
        // one: left and right for a vertical arm, up and down for a
        // horizontal one.
        let (low, high) = if vertical {
            (arms[3], arms[1])
        } else {
            (arms[0], arms[2])
        };
        let lo = centre(along, light) - light;
        let hi = centre(along, light) + light;
        // Where a stroke of a double arm stops at the centre, from the
        // perpendicular arm on its own side (`near`) and the one
        // opposite: a double near arm stops it at that arm's inner
        // stroke, a double opposite one carries it to the outer stroke,
        // and a single one meets it across its width.
        let meet = |near: W, other: W| -> i32 {
            match (near, other) {
                (D, _) => {
                    if inward {
                        lo + light
                    } else {
                        hi
                    }
                }
                (N, D) => {
                    if inward {
                        hi + light
                    } else {
                        lo
                    }
                }
                (N, N) => {
                    if inward {
                        centre(along, light) + light
                    } else {
                        centre(along, light)
                    }
                }
                _ => {
                    let t = thickness(near).max(thickness(other));
                    if inward {
                        centre(along, t) + t
                    } else {
                        centre(along, t)
                    }
                }
            }
        };
        let strokes: Vec<(i32, i32, i32)> = if weight == D {
            // The low stroke turns towards the low perpendicular arm,
            // the high one towards the high arm, as ╔ and ╬ nest.
            let a = centre(across, light) - light;
            let b = centre(across, light) + light;
            vec![(a, light, meet(low, high)), (b, light, meet(high, low))]
        } else {
            let t = thickness(weight);
            let stop = if low == D || high == D {
                if inward { hi + light } else { lo }
            } else {
                let tp = thickness(low).max(thickness(high));
                let tp = if tp == 0 { t } else { tp };
                if inward {
                    centre(along, tp) + tp
                } else {
                    centre(along, tp)
                }
            };
            vec![(centre(across, t), t, stop)]
        };
        for (at, t, stop) in strokes {
            let (a0, a1) = if inward { (0, stop) } else { (stop, along) };
            if vertical {
                canvas.fill(at, a0, at + t, a1, 255);
            } else {
                canvas.fill(a0, at, a1, at + t, 255);
            }
        }
    }
}
