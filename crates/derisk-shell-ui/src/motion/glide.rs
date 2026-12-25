//! Things that glide to their new place when they move.

use derisk_motion::Ease;
use mcsapi_canvas::{Canvas, Id, Pos2, Vec2};

use super::{enabled, now, progress};

#[derive(Clone, Copy)]
struct Glide {
    at: Pos2,
    from: Vec2,
    start: f64,
}

/// How far from `at` to draw something laid out there, so that when its
/// place moves it glides to the new one over `ms` instead of jumping: an
/// offset that starts at the old place and eases to zero. Something seen
/// for the first time doesn't glide.
#[must_use]
pub fn glide(canvas: &Canvas, id: Id, at: Pos2, ms: f32, ease: Ease) -> Vec2 {
    let now = now(canvas);
    let frame = canvas.frame().number;
    let offset = |g: &Glide| g.from * (1.0 - ease.at(progress(now, g.start, ms)));
    let seen_id = id.with("seen");
    let fresh = canvas.recall(seen_id).is_none_or(|f: u64| f + 1 < frame);
    canvas.keep(seen_id, frame);
    let mut g = canvas.recall(id).unwrap_or(Glide {
        at,
        from: Vec2::ZERO,
        start: now,
    });
    if fresh || !enabled(canvas) {
        g = Glide {
            at,
            from: Vec2::ZERO,
            start: now,
        };
    } else if g.at != at {
        // From wherever it is drawn now.
        let drawn = g.at + offset(&g);
        g = Glide {
            at,
            from: drawn - at,
            start: now,
        };
    }
    canvas.keep(id, g);
    let v = offset(&g);
    if v != Vec2::ZERO {
        canvas.request_repaint();
    }
    v
}
