//! Motion in the chrome: values that ease toward their targets, things
//! that fade in when they first appear and glide when they move, on the
//! launch film's curves ([`derisk_motion::ease`]).
//!
//! The chrome is painted from scratch every frame, so each helper keeps its
//! own state on the canvas under the ID it is given, and asks for another
//! frame while it is moving. With motion off (reduced motion, or
//! the Look setting) every helper returns its end state at once.
//!
//! Every helper times itself on [`now`], which runs faster than the
//! canvas's clock as the person gets used to the desktop ([`set_speed`]), so all of
//! the chrome's motion quickens together, delays and chained steps too.

use mcsapi_canvas::{Canvas, Id, Pos2, Vec2};

use derisk_motion::{Ease, MotionClock};

mod shape;

pub use shape::{lerp_rect, outline};

/// Turns motion on or off for every helper in `canvas`, for this frame on.
pub fn set_enabled(canvas: &Canvas, enabled: bool) {
    canvas.keep(Id::new("derisk-motion-off"), !enabled);
}

/// Whether motion is on in `canvas`.
#[must_use]
pub fn enabled(canvas: &Canvas) -> bool {
    !canvas.recall(Id::new("derisk-motion-off")).unwrap_or(false)
}

/// Runs motion in `canvas` `speed` times as fast as the film, for this frame
/// on: 1 on a new desktop, more on one the person knows.
pub fn set_speed(canvas: &Canvas, speed: f32) {
    clock(canvas, |c| c.set_speed(speed));
}

/// The motion clock, in milliseconds: the canvas's, sped up by [`set_speed`].
#[must_use]
pub fn now(canvas: &Canvas) -> f64 {
    clock(canvas, |_| ())
}

/// Brings the motion clock up to the canvas's, then applies `change`;
/// returns the time before the change.
fn clock(canvas: &Canvas, change: impl FnOnce(&mut MotionClock)) -> f64 {
    let id = Id::new("derisk-motion-clock");
    let real = canvas.frame().input.time * 1000.0;
    let mut clock: MotionClock = canvas.recall(id).unwrap_or_default();
    let at = clock.at(real);
    change(&mut clock);
    canvas.keep(id, clock);
    at
}

/// Eased progress through `ms` since `since` (ms on [`now`]'s clock),
/// asking for frames until it is done.
#[must_use]
pub fn since(canvas: &Canvas, since: f64, ms: f32, ease: Ease) -> f32 {
    if !enabled(canvas) {
        return 1.0;
    }
    let t = ((now(canvas) - since) as f32 / ms).clamp(0.0, 1.0);
    if t < 1.0 {
        canvas.request_repaint();
    }
    ease.at(t)
}

#[derive(Clone, Copy)]
struct Tween {
    from: f32,
    to: f32,
    start: f64,
}

/// A value that eases to `target` over `ms` each time the target changes,
/// starting from wherever it was. The first call starts at the target.
#[must_use]
pub fn tween(canvas: &Canvas, id: Id, target: f32, ms: f32, ease: Ease) -> f32 {
    let now = now(canvas);
    let mut tw = canvas.recall(id).unwrap_or(Tween {
        from: target,
        to: target,
        start: now,
    });
    let value = |tw: &Tween| {
        let t = ((now - tw.start) as f32 / ms).clamp(0.0, 1.0);
        tw.from + (tw.to - tw.from) * ease.at(t)
    };
    if !enabled(canvas) {
        tw = Tween {
            from: target,
            to: target,
            start: now,
        };
    } else if tw.to != target {
        tw = Tween {
            from: value(&tw),
            to: target,
            start: now,
        };
    }
    canvas.keep(id, tw);
    let v = value(&tw);
    if v != tw.to {
        canvas.request_repaint();
    }
    v
}

#[derive(Clone, Copy)]
struct Seen {
    first: f64,
    frame: u64,
}

/// When `id` was first asked about without a break of a frame: the time
/// it appeared, for fading it in. Something that goes away and comes back
/// appears again.
#[must_use]
pub fn appeared(canvas: &Canvas, id: Id) -> f64 {
    let now = now(canvas);
    let frame = canvas.frame().number;
    let seen = canvas.recall(id).filter(|s: &Seen| s.frame + 1 >= frame);
    let first = seen.map_or(now, |seen| seen.first);
    canvas.keep(id, Seen { first, frame });
    first
}

/// Eased progress, over `ms`, of `id` appearing (see [`appeared`]), with
/// a `delay` first.
#[must_use]
pub fn appear(canvas: &Canvas, id: Id, delay: f32, ms: f32, ease: Ease) -> f32 {
    let first = appeared(canvas, id);
    since(canvas, first + f64::from(delay), ms, ease)
}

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
    let offset = |g: &Glide| {
        let t = ((now - g.start) as f32 / ms).clamp(0.0, 1.0);
        g.from * (1.0 - ease.at(t))
    };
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
