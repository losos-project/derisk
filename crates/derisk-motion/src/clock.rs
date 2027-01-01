//! The clock motion is timed on.

/// Time for motion, in milliseconds: a clock that runs `speed` times as
/// fast as the one it follows, so every animation timed on it takes
/// `1 / speed` as long. The speed rises as the person gets used to the
/// desktop (derisk-settings' familiarity); a change carries on from
/// where the clock is instead of jumping, so nothing in flight skips.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionClock {
    /// The followed clock's time when last asked, `None` before that.
    real: Option<f64>,
    at: f64,
    speed: f32,
}

impl Default for MotionClock {
    fn default() -> Self {
        Self {
            real: None,
            at: 0.0,
            speed: 1.0,
        }
    }
}

impl MotionClock {
    /// From now on, runs `speed` times as fast as the clock followed.
    pub fn set_speed(&mut self, speed: f32) {
        self.speed = speed.max(f32::EPSILON);
    }

    /// The speed set last.
    #[must_use]
    pub fn speed(&self) -> f32 {
        self.speed
    }

    /// The time when the followed clock reads `real_ms`. It starts where
    /// that clock is, so at speed 1 the two read the same.
    pub fn at(&mut self, real_ms: f64) -> f64 {
        match self.real {
            None => self.at = real_ms,
            // A clock that steps back holds still rather than rewinding, and
            // goes on from there. Waiting until it is where it was would
            // stop every window half way: a virtual PC that was paused can
            // read minutes ahead once.
            Some(last) => self.at += (real_ms - last).max(0.0) * f64::from(self.speed),
        }
        self.real = Some(real_ms);
        self.at
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::f;

    #[test]
    fn a_quicker_clock_carries_on_from_where_it_is() {
        let mut clock = MotionClock::default();
        assert!((clock.at(1000.0) - 1000.0).abs() < 1e-9);
        assert!((clock.at(1100.0) - 1100.0).abs() < 1e-9);
        clock.set_speed(4.0);
        // A 22-frame opening takes a quarter as long.
        assert!((clock.at(1100.0) - 1100.0).abs() < 1e-9);
        let opened = clock.at(1100.0 + f64::from(f(22)) / 4.0);
        assert!((opened - (1100.0 + f64::from(f(22)))).abs() < 1e-9);
        clock.set_speed(1.0);
        let now = clock.at(2000.0);
        assert!((clock.at(1900.0) - now).abs() < 1e-9);
        assert!((clock.at(1910.0) - now - 10.0).abs() < 1e-9);
    }

    #[test]
    fn one_reading_far_ahead_does_not_stop_it() {
        let mut clock = MotionClock::default();
        clock.at(1000.0);
        let ahead = clock.at(900_000.0);
        assert!((clock.at(1016.0) - ahead).abs() < 1e-9);
        let opened = clock.at(1016.0 + f64::from(f(24)));
        assert!((opened - ahead - f64::from(f(24))).abs() < 1e-9);
    }
}
