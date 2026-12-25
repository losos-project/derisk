//! The shapes that move: a rectangle on its way to another, and an outline
//! that traces itself.

use mcsapi_canvas::{Pos2, Rect, Vec2};

/// `a` to `b` by `t`.
#[must_use]
pub fn lerp_rect(a: Rect, b: Rect, t: f32) -> Rect {
    Rect::from_min_max(a.min + (b.min - a.min) * t, a.max + (b.max - a.max) * t)
}

/// The first `t` (0–1) of the outline of `r`, its top corners rounded by
/// `radius`, as a line: from the top-left corner's end, clockwise, the
/// way the film's relay traces a window's focus border.
#[must_use]
pub fn outline(r: Rect, radius: f32, t: f32) -> Vec<Pos2> {
    use std::f32::consts::{FRAC_PI_2, PI};
    let radius = radius.min(r.width() / 2.0).min(r.height() / 2.0).max(0.0);
    let arc = |c: Pos2, from: f32, out: &mut Vec<Pos2>| {
        for i in 1_u8..=8 {
            let a = from + FRAC_PI_2 * f32::from(i) / 8.0;
            out.push(c + Vec2::new(a.cos(), a.sin()) * radius);
        }
    };
    let mut path = vec![
        Pos2::new(r.left() + radius, r.top()),
        Pos2::new(r.right() - radius, r.top()),
    ];
    arc(
        Pos2::new(r.right() - radius, r.top() + radius),
        -FRAC_PI_2,
        &mut path,
    );
    path.push(r.max);
    path.push(r.left_bottom());
    path.push(Pos2::new(r.left(), r.top() + radius));
    arc(
        Pos2::new(r.left() + radius, r.top() + radius),
        PI,
        &mut path,
    );
    if t >= 1.0 {
        return path;
    }
    let total: f32 = path.windows(2).map(|w| w[0].distance(w[1])).sum();
    let mut left = total * t.max(0.0);
    let mut out = vec![path[0]];
    for w in path.windows(2) {
        let d = w[0].distance(w[1]);
        if d >= left {
            out.push(w[0] + (w[1] - w[0]) * (left / d.max(f32::EPSILON)));
            break;
        }
        left -= d;
        out.push(w[1]);
    }
    out
}
