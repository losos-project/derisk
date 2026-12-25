//! One window's motion, and where it has got to by now.

use mcsapi::Geometry;

use super::rect::RectF;
use crate::{
    animation::{Ease, ease, f, hit_pulse},
    shell::Mode,
};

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

impl Track {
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
                opacity = (ease::OUT.at(t) * 255.0).round() as u8;
            }
        }
        if let Some((start, across)) = self.pulse {
            let ms = (now - start) as f32;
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
    ((now - start) as f32 / ms).clamp(0.0, 1.0)
}
