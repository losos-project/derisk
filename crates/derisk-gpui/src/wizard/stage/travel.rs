//! The way from one page to the next, and through the work.

use std::time::{Duration, Instant};

use derisk_scene::{Along, Stop};

/// Where the flow is, moving towards where it was last told to be.
#[derive(Clone, Copy, Debug)]
pub struct Travel {
    from: f32,
    page: f32,
    began: Instant,
    work: f32,
    worked: f32,
    seen: Instant,
}

impl Travel {
    /// How long one page's way takes; several at once take a little longer.
    const PAGE: Duration = Duration::from_millis(1050);
    /// How quickly the picture catches up with the work.
    const CATCH_UP: f32 = 0.45;

    /// At rest on the first page.
    pub fn new(now: Instant) -> Self {
        Self {
            from: 0.0,
            page: 0.0,
            // Long enough ago for the first page to be there at once.
            began: now.checked_sub(Self::PAGE * 4).unwrap_or(now),
            work: 0.0,
            worked: 0.0,
            seen: now,
        }
    }

    /// Heads for `at`: a page, and past the working one how far the work is.
    pub fn aim(&mut self, at: f32, now: Instant) {
        let page = at.min(Stop::Working.at());
        if (page - self.page).abs() > f32::EPSILON {
            self.from = self.at(now);
            self.page = page;
            self.began = now;
            self.worked = 0.0;
        }
        self.work = (at - page).max(0.0);
        // The work shows once its page is there.
        let passed = now.duration_since(self.seen).as_secs_f32();
        self.seen = now;
        if self.way(now) >= 1.0 {
            let caught = 1.0 - (-passed / Self::CATCH_UP).exp();
            self.worked += (self.work - self.worked) * caught;
            if (self.work - self.worked).abs() < 0.0015 {
                self.worked = self.work;
            }
        }
    }

    /// How much of the way to the page is behind, 0 to 1.
    fn way(&self, now: Instant) -> f32 {
        let pages = (self.page - self.from).abs().max(1.0).sqrt();
        let whole = Self::PAGE.as_secs_f32() * pages;
        (now.duration_since(self.began).as_secs_f32() / whole).min(1.0)
    }

    /// Where the picture is.
    pub fn at(&self, now: Instant) -> f32 {
        let way = Along::step(self.way(now), 0.0, 1.0);
        Along::mix(self.from, self.page, way) + self.worked
    }

    /// The page headed for, with the work so far: what the words are about.
    pub fn told(&self) -> f32 {
        self.page + self.worked
    }

    /// How far the page's words have come in, 0 to 1. They wait for the
    /// ground they are written on.
    pub fn arrived(&self, now: Instant) -> f32 {
        Along::step(self.way(now), 0.5, 1.0)
    }

    /// Whether anything still moves.
    pub fn moving(&self, now: Instant) -> bool {
        self.way(now) < 1.0 || (self.work - self.worked).abs() > f32::EPSILON
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_travels_to_a_page_and_then_follows_the_work() {
        let start = Instant::now();
        let later = |ms| start + Duration::from_millis(ms);
        let mut travel = Travel::new(start);
        assert!(!travel.moving(start));
        travel.aim(4.0, start);
        assert!(travel.moving(later(10)) && travel.at(later(500)) < 4.0);
        assert!((travel.at(later(3000)) - 4.0).abs() < 1e-5);
        // The work has begun before its page is there: the page comes first.
        travel.aim(5.5, later(3000));
        travel.aim(5.5, later(3100));
        assert!(travel.at(later(3100)) < 5.0);
        for ms in (4100..12000).step_by(100) {
            travel.aim(5.5, later(ms));
        }
        assert!((travel.at(later(12000)) - 5.5).abs() < 0.01);
        assert!(!travel.moving(later(12000)));
        // Back to the disks after a failure.
        travel.aim(2.0, later(12000));
        assert!(travel.at(later(12100)) > 2.0);
        assert!((travel.at(later(20000)) - 2.0).abs() < 1e-5);
    }
}
