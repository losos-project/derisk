//! Arithmetic on how far along something is.

use derisk_nearest::Nearest;

/// Pieces of a move, each 0 before it and 1 after it.
#[derive(Clone, Copy, Debug)]
pub struct Along;

impl Along {
    /// How far `value` is from `from` to `to`, 0 to 1.
    #[must_use]
    pub fn ramp(value: f32, from: f32, to: f32) -> f32 {
        ((value - from) / (to - from)).clamp(0.0, 1.0)
    }

    /// The same, slow at both ends.
    #[must_use]
    pub fn step(value: f32, from: f32, to: f32) -> f32 {
        let t = Self::ramp(value, from, to);
        t * t * (3.0 - 2.0 * t)
    }

    /// The number `t` of the way from `a` to `b`.
    #[must_use]
    pub fn mix(a: f32, b: f32, t: f32) -> f32 {
        a + (b - a) * t
    }

    /// The value at `at` in `values`, which stand at 0, 1, 2 and on.
    #[must_use]
    pub fn table(values: &[f32], at: f32) -> f32 {
        let last = values.len().saturating_sub(1);
        let i = last.min(at.max(0.0).nearest());
        let next = values[(i + 1).min(last)];
        let start: f32 = i.nearest();
        Self::mix(values[i], next, (at - start).clamp(0.0, 1.0))
    }
}
