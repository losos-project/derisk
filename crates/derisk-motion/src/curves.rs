//! Easing curves and the small functions motion is built from.

use derisk_nearest::Nearest;

use crate::f;

/// A CSS `cubic-bezier(x1, y1, x2, y2)` easing: progress through time in,
/// progress through the move out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ease {
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
}

impl Ease {
    /// The curve through (0, 0), (x1, y1), (x2, y2) and (1, 1).
    #[must_use]
    pub const fn new(x1: f32, y1: f32, x2: f32, y2: f32) -> Self {
        Self { x1, y1, x2, y2 }
    }

    /// Eased progress at `t` (clamped to 0–1).
    #[must_use]
    pub fn at(&self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        if t <= 0.0 || t >= 1.0 {
            return t;
        }
        let s = self.solve_x(t);
        bezier(s, self.y1, self.y2)
    }

    /// The curve parameter where x is `x`: Newton's method, with bisection
    /// where the slope is too flat for it.
    fn solve_x(&self, x: f32) -> f32 {
        let mut s = x;
        for _ in 0..8 {
            let err = bezier(s, self.x1, self.x2) - x;
            if err.abs() < 1e-6 {
                return s;
            }
            let slope = bezier_slope(s, self.x1, self.x2);
            if slope.abs() < 1e-6 {
                break;
            }
            s -= err / slope;
        }
        let (mut lo, mut hi) = (0.0, 1.0);
        s = x;
        for _ in 0..32 {
            let v = bezier(s, self.x1, self.x2);
            if (v - x).abs() < 1e-6 {
                break;
            }
            if v < x {
                lo = s;
            } else {
                hi = s;
            }
            s = f32::midpoint(lo, hi);
        }
        s
    }
}

/// One axis of the cubic through 0, `p1`, `p2` and 1.
fn bezier(s: f32, p1: f32, p2: f32) -> f32 {
    let u = 1.0 - s;
    3.0 * u * u * s * p1 + 3.0 * u * s * s * p2 + s * s * s
}

fn bezier_slope(s: f32, p1: f32, p2: f32) -> f32 {
    let u = 1.0 - s;
    3.0 * u * u * p1 + 6.0 * u * s * (p2 - p1) + 3.0 * s * s * (1.0 - p2)
}

/// The film's easing tokens, named for how they feel. Entrances decay,
/// exits accelerate.
pub mod ease {
    use super::Ease;

    /// Expo-out: arrivals and reveals.
    pub const OUT: Ease = Ease::new(0.16, 1.0, 0.3, 1.0);
    /// Quint-out: gentle settles.
    pub const OUT_SOFT: Ease = Ease::new(0.22, 1.0, 0.36, 1.0);
    /// Expo-in: implosions and hard snaps out.
    pub const IN: Ease = Ease::new(0.7, 0.0, 0.84, 0.0);
    /// Cubic-in-out: drifts and short fades.
    pub const SMOOTH: Ease = Ease::new(0.65, 0.0, 0.35, 1.0);
    /// Small UI state changes.
    pub const UI: Ease = Ease::new(0.4, 0.0, 0.2, 1.0);
    /// Moves of a few hundred pixels with a soft landing.
    pub const GLIDE: Ease = Ease::new(0.47, 0.2, 0.15, 1.0);
    /// Starts from rest and ends at rest: chains after another move.
    pub const REST: Ease = Ease::new(0.45, 0.0, 0.1, 1.0);
    /// Expo-in-out: whips and slides.
    pub const IN_OUT: Ease = Ease::new(0.87, 0.0, 0.13, 1.0);
    /// The film's camera: a slow start and a long settle, for something
    /// growing to fill the screen.
    pub const CAM: Ease = Ease::new(0.48, 0.1, 0.0, 0.9);
}

/// Eased progress of `now` through `[from, to]` (milliseconds), 0 before and
/// 1 after.
#[must_use]
pub fn progress(now: f32, from: f32, to: f32, ease: Ease) -> f32 {
    if to <= from {
        return if now >= to { 1.0 } else { 0.0 };
    }
    ease.at((now - from) / (to - from))
}

/// When the `i`th of `n` things starts, spread evenly over `span` (ms):
/// how the film staggers a group in.
#[must_use]
pub fn stagger(i: usize, n: usize, span: f32) -> f32 {
    if n > 1 {
        let (i, last): (f32, f32) = (i.nearest(), (n - 1).nearest());
        span * (i / last).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// A hit's envelope `ms` after it: up to 1 in 2 frames, then an exponential
/// decay over about 30 (0 before the hit and once it has died away). Scales
/// a pop: `1.0 + 0.12 * hit_pulse(ms)`.
#[must_use]
pub fn hit_pulse(ms: f32) -> f32 {
    let (attack, tau) = (f(2), f(5));
    if ms <= 0.0 || ms > attack + 6.0 * tau {
        0.0
    } else if ms < attack {
        (ms / attack * std::f32::consts::FRAC_PI_2).sin()
    } else {
        (-(ms - attack) / tau).exp()
    }
}

/// A point `t` of the way along a gentle arc from `a` to `b`, bowed to the
/// left of travel by `bow` times the distance (negative bows right): how
/// the dot flies.
#[must_use]
pub fn arc(a: (f32, f32), b: (f32, f32), t: f32, bow: f32) -> (f32, f32) {
    let mid = (f32::midpoint(a.0, b.0), f32::midpoint(a.1, b.1));
    let c = (mid.0 - (b.1 - a.1) * bow, mid.1 + (b.0 - a.0) * bow);
    let lerp = |p: f32, q: f32| p + (q - p) * t;
    (
        lerp(lerp(a.0, c.0), lerp(c.0, b.0)),
        lerp(lerp(a.1, c.1), lerp(c.1, b.1)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eases_run_from_zero_to_one() {
        for e in [ease::OUT, ease::IN, ease::SMOOTH, ease::GLIDE, ease::REST] {
            assert!(e.at(0.0).abs() < 1e-6);
            assert!((e.at(1.0) - 1.0).abs() < 1e-6);
            assert!((0.0..=1.0).contains(&e.at(0.5)));
        }
        // Symmetric curves cross the middle in the middle.
        assert!((ease::SMOOTH.at(0.5) - 0.5).abs() < 1e-4);
        // Expo-out is most of the way there early; expo-in barely started.
        assert!(ease::OUT.at(0.2) > 0.7);
        assert!(ease::IN.at(0.5) < 0.1);
    }

    #[test]
    fn a_hit_peaks_then_dies_away() {
        assert!(hit_pulse(0.0).abs() < 1e-6);
        assert!((hit_pulse(f(2)) - 1.0).abs() < 1e-3);
        assert!(hit_pulse(f(10)) < 0.3);
        assert!(hit_pulse(f(40)).abs() < 1e-6);
    }

    #[test]
    fn the_arc_ends_where_it_aims() {
        assert_eq!(arc((0.0, 0.0), (100.0, 50.0), 0.0, 0.2), (0.0, 0.0));
        let end = arc((0.0, 0.0), (100.0, 50.0), 1.0, 0.2);
        assert!((end.0 - 100.0).abs() < 1e-4 && (end.1 - 50.0).abs() < 1e-4);
    }
}
