//! One window's motion, and where it has got to by now.

use mcsapi::Geometry;

use super::rect::{RectF, slide_from};
use crate::shell::Mode;
use derisk_motion::{Ease, ease, f, hit_pulse};
use derisk_nearest::Nearest;

/// How far a snap nudges a window, in pixels.
const PULSE: f32 = 6.0;

/// One window's motion.
#[derive(Clone, Copy, Debug)]
pub(super) struct Track {
    pub(super) frame: Geometry,
    pub(super) mode: Mode,
    /// Where it was drawn last frame.
    pub(super) drawn: RectF,
    /// Moving from a rectangle to its frame: from where, since when (ms),
    /// over how long, on which curve.
    pub(super) moving: Option<(RectF, f64, f32, Ease)>,
    /// Fading in since when (ms).
    pub(super) fading: Option<f64>,
    /// Nudged by a snap since when (ms), and which way across.
    pub(super) pulse: Option<(f64, f32)>,
}

/// How far an opening window starts scaled down.
const OPEN_SCALE: f32 = 0.94;

impl Track {
    /// A window that rests in `frame`.
    pub(super) fn still(frame: Geometry, mode: Mode) -> Self {
        Self {
            frame,
            mode,
            drawn: RectF::of(frame),
            moving: None,
            fading: None,
            pulse: None,
        }
    }

    /// The window as it opens at `now` (ms): it slides in from the edge of
    /// `area` when it takes that half, and grows and fades in otherwise.
    pub(super) fn opening(mut self, area: Geometry, now: f64) -> Self {
        self.moving = Some(if let Some(from) = slide_from(self.frame, area) {
            (from, now, f(26), ease::OUT)
        } else {
            self.fading = Some(now);
            (self.drawn.scaled(OPEN_SCALE), now, f(22), ease::OUT)
        });
        self
    }

    /// Where the window, whose frame is `frame`, is drawn at `now` (ms), and
    /// how opaque; what has finished moving is forgotten.
    pub(super) fn draw(&mut self, frame: RectF, now: f64) -> (RectF, u8) {
        let mut drawn = frame;
        if let Some((from, start, ms, curve)) = self.moving {
            let t = progress(now, start, ms);
            if t >= 1.0 {
                self.moving = None;
            } else {
                drawn = from.lerp(frame, curve.at(t));
            }
        }
        let mut opacity = 255;
        if let Some(start) = self.fading {
            let t = progress(now, start, f(22));
            if t >= 1.0 {
                self.fading = None;
            } else {
                opacity = (ease::OUT.at(t) * 255.0).round().nearest();
            }
        }
        if let Some((start, across)) = self.pulse {
            let ms: f32 = (now - start).nearest();
            let nudge = hit_pulse(ms);
            if ms > 0.0 && nudge == 0.0 {
                self.pulse = None;
            } else {
                drawn.x += across * PULSE * nudge;
            }
        }
        (drawn, opacity)
    }
}

/// How far through `ms` since `start` it is at `now`, from 0 to 1.
fn progress(now: f64, start: f64, ms: f32) -> f32 {
    let passed: f32 = (now - start).nearest();
    (passed / ms).clamp(0.0, 1.0)
}
