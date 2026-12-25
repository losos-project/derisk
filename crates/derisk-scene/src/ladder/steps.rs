//! Where the ladder's pools are, and how the salmon gets up it.

use derisk_nearest::Nearest;

use crate::{Along, Frame, Moment, Room, Stop};

/// The ladder in one window.
#[derive(Clone, Copy, Debug)]
pub struct Steps {
    pub room: Room,
}

impl Steps {
    /// How deep the water in a pool is, in the window's height.
    const DEEP: f32 = 0.085;
    /// Where the first pool ends, in the window's width.
    const LANDING: f32 = 0.50;
    /// How wide each of the others is.
    const WIDE: f32 = 0.098;
    /// How far down the first pool's water is, and how far up each one's
    /// is from the last.
    const LOW: f32 = 0.905;
    const RISE: f32 = 0.105;
    /// The last pool is a lock, which lifts the salmon this high.
    const HIGH: f32 = 0.17;

    /// The water in pool `i`, 0 to 5, at its lowest.
    pub fn pool(self, i: u8) -> Frame {
        let Room { w, h } = self.room;
        let y = (Self::LOW - Self::RISE * f32::from(i)) * h;
        let deep = Self::DEEP * h;
        if i == 0 {
            return Frame::new(-10.0, y, Self::LANDING * w + 10.0, h - y);
        }
        let x = (Self::LANDING + Self::WIDE * f32::from(i - 1)) * w;
        let wide = if i == Self::lock() {
            w - x
        } else {
            Self::WIDE * w
        };
        Frame::new(x, y, wide, deep)
    }

    /// The pool that is a lock.
    pub fn lock() -> u8 {
        Stop::Working as u8
    }

    /// The lock's water, as high as the work has come.
    pub fn risen(self, moment: &Moment) -> Frame {
        let low = self.pool(Self::lock());
        let y = Along::mix(low.y, self.top(), moment.worked());
        Frame::new(low.x, y, low.w, low.y + low.h - y)
    }

    /// Where the lock is full.
    pub fn top(self) -> f32 {
        Self::HIGH * self.room.h
    }

    /// How long the salmon is.
    pub fn salmon(self) -> f32 {
        (Self::WIDE * self.room.w * 0.98).min(self.room.h * 0.2)
    }

    /// Its middle while it rests in pool `i`.
    fn rest(self, i: u8, moment: &Moment) -> (f32, f32) {
        let pool = if i >= Self::lock() {
            self.risen(moment)
        } else {
            self.pool(i)
        };
        let x = if i == 0 {
            pool.x + pool.w * 0.80
        } else {
            pool.x + pool.w * 0.52
        };
        (x, pool.y + Self::DEEP * self.room.h * 0.52)
    }

    /// Its middle and the way it points, resting or leaping.
    pub fn at(self, moment: &Moment) -> ((f32, f32), f32) {
        let i = Self::lock().min(moment.at.floor().nearest());
        let from = self.rest(i, moment);
        let t = if moment.at < Stop::Working.at() {
            moment.at.fract()
        } else {
            0.0
        };
        if t == 0.0 {
            let (x, y) = from;
            let place = (x + 5.0 * moment.sway(40), y + 2.0 * moment.sway(24));
            return (place, -0.06 + 0.05 * moment.sway(32));
        }
        let to = self.rest(i + 1, moment);
        // Down a little before the leap, then over the wall in an arch.
        let high = self.room.h * 0.17;
        let height = |t: f32| Along::mix(from.1, to.1, t) - high * 4.0 * t * (1.0 - t);
        let slope = (height(t + 0.01) - height(t - 0.01)) / 0.02;
        let place = (Along::mix(from.0, to.0, t), height(t));
        (place, slope.atan2(to.0 - from.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_rests_in_a_pool_a_page_and_leaps_over_the_walls_between() {
        let steps = Steps {
            room: Room::new(1280.0, 800.0),
        };
        let at = |at| {
            let moment = Moment {
                at,
                ..Moment::default()
            };
            steps.at(&moment).0
        };
        for i in 0..Steps::lock() {
            let pool = steps.pool(i);
            let (x, y) = at(f32::from(i));
            assert!(x > pool.x && x < pool.x + pool.w && y > pool.y);
            assert!(at(f32::from(i) + 0.5).1 < steps.pool(i + 1).y, "clears {i}");
        }
        assert!(at(5.9).1 < at(5.1).1, "the lock lifts it");
    }
}
