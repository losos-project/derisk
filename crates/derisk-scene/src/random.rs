//! Numbers that look random and come out the same every time.

use derisk_nearest::Nearest;

/// The front page's generator, so its woods grow here as they do there.
#[derive(Clone, Debug)]
pub struct Random(u64);

impl Random {
    /// The numbers that follow from `seed`, which is not 0.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// The next one, from 0 to 1.
    pub fn next(&mut self) -> f32 {
        self.0 = self.0 * 16807 % 2_147_483_647;
        let number: f32 = self.0.nearest();
        number / 2_147_483_647.0
    }

    /// The next one, from `from` to `to`.
    pub fn between(&mut self, from: f32, to: f32) -> f32 {
        from + (to - from) * self.next()
    }
}
