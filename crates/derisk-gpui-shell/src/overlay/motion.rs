//! Motion inside an overlay: things that fade in when they first appear and
//! glide when their place changes, on the launch film's curves.

use derisk_nearest::Nearest;
use std::{collections::HashMap, time::Instant};

use derisk_motion::{Ease, MotionClock};
use gpui::Window;

/// How fast things move.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pace {
    /// How many times as fast as the film.
    pub speed: f32,
    /// Whether nothing moves at all.
    pub still: bool,
}

/// What is known of one thing that moves.
#[derive(Clone, Copy)]
struct Known {
    first: f64,
    frame: u64,
    place: f32,
    from: f32,
    since: f64,
}

/// The motion of a window, asked about anew for every picture.
pub(crate) struct Motion {
    clock: MotionClock,
    began: Instant,
    still: bool,
    now: f64,
    frame: u64,
    moving: bool,
    known: HashMap<String, Known>,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            clock: MotionClock::default(),
            began: Instant::now(),
            still: false,
            now: 0.0,
            frame: 0,
            moving: false,
            known: HashMap::new(),
        }
    }
}

impl Motion {
    /// Starts a picture. What was not in the last one appears again.
    pub(crate) fn start(&mut self, pace: Pace) {
        let real = self.began.elapsed().as_secs_f64() * 1000.0;
        self.tick(pace, real);
    }

    fn tick(&mut self, pace: Pace, real: f64) {
        self.now = self.clock.at(real);
        self.clock.set_speed(pace.speed);
        self.still = pace.still;
        self.moving = false;
        let last = self.frame;
        self.known.retain(|_, known| known.frame == last);
        self.frame += 1;
    }

    /// Ends the picture: another one follows while something moves.
    pub(crate) fn finish(&self, window: &Window) {
        if self.moving {
            window.request_animation_frame();
        }
    }

    /// The time, in the film's milliseconds.
    pub(crate) fn now(&self) -> f64 {
        self.now
    }

    /// How far along something is that began at `since` and takes `ms`.
    pub(crate) fn since(&mut self, since: f64, ms: f32, ease: Ease) -> f32 {
        ease.at(self.even(since, ms))
    }

    /// The same at an even speed.
    pub(crate) fn even(&mut self, since: f64, ms: f32) -> f32 {
        if self.still {
            return 1.0;
        }
        let passed: f32 = (self.now - since).nearest();
        let t = (passed / ms).clamp(0.0, 1.0);
        self.moving |= t < 1.0;
        t
    }

    /// How far `key` has appeared, `delay` after it was first shown.
    pub(crate) fn appear(&mut self, key: &str, delay: f32, ms: f32, ease: Ease) -> f32 {
        let first = self.known(key, None).first;
        self.since(first + f64::from(delay), ms, ease)
    }

    /// How far from `place` to draw `key`, on its way there from where it
    /// was. Something new does not move.
    pub(crate) fn glide(&mut self, key: &str, place: f32, ms: f32, ease: Ease) -> f32 {
        let known = self.known(key, Some(place));
        let left = |since, from: f32, this: &mut Self| from * (1.0 - this.since(since, ms, ease));
        if (known.place - place).abs() < f32::EPSILON {
            return left(known.since, known.from, self);
        }
        let from = known.place + left(known.since, known.from, self) - place;
        let now = self.now;
        if let Some(known) = self.known.get_mut(key) {
            (known.place, known.from, known.since) = (place, from, now);
        }
        left(now, from, self)
    }

    fn known(&mut self, key: &str, place: Option<f32>) -> Known {
        let new = Known {
            first: self.now,
            frame: self.frame,
            place: place.unwrap_or_default(),
            from: 0.0,
            since: self.now,
        };
        let known = self.known.entry(key.to_owned()).or_insert(new);
        known.frame = self.frame;
        *known
    }
}

#[cfg(test)]
mod tests {
    use derisk_motion::ease;

    use super::{Motion, Pace};

    const PACE: Pace = Pace {
        speed: 1.0,
        still: false,
    };

    /// Checks that `value` is `expected`, but for rounding.
    fn assert_near(value: f32, expected: f32) {
        assert!((value - expected).abs() < 1e-6, "{value} is not {expected}");
    }

    #[test]
    fn a_new_thing_fades_in_and_a_moved_one_glides() {
        let mut motion = Motion::default();
        let mut at = |real, place| {
            motion.tick(PACE, real);
            let shown = motion.appear("fade", 0.0, 100.0, ease::SMOOTH);
            (shown, motion.glide("row", place, 100.0, ease::SMOOTH))
        };
        assert_eq!(at(0.0, 10.0), (0.0, 0.0));
        assert_eq!(at(100.0, 50.0), (1.0, -40.0));
        assert!((at(150.0, 50.0).1 + 20.0).abs() < 0.1);
        assert_near(at(200.0, 50.0).1, 0.0);
    }

    #[test]
    fn what_went_away_appears_again() {
        let mut motion = Motion::default();
        for (real, shown) in [(0.0, 0.0), (100.0, 1.0)] {
            motion.tick(PACE, real);
            assert_near(motion.appear("a", 0.0, 100.0, ease::OUT), shown);
        }
        motion.tick(PACE, 200.0);
        motion.tick(PACE, 300.0);
        assert_near(motion.appear("a", 0.0, 100.0, ease::OUT), 0.0);
        let still = Pace {
            still: true,
            ..PACE
        };
        motion.tick(still, 301.0);
        assert_near(motion.appear("b", 0.0, 100.0, ease::OUT), 1.0);
    }
}
