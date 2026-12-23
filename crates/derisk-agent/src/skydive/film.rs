//! The last seconds of the screen, for a model quick enough to follow them.

use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

use crate::skydive::desktop::DesktopClient;

/// Small pictures of the screen, taken while nothing else happens. A model
/// that takes long over a picture gets none: they would only be old.
#[derive(Debug)]
pub(super) struct Film {
    pictures: VecDeque<String>,
    next: Instant,
    follows: bool,
}

impl Default for Film {
    fn default() -> Self {
        Self {
            pictures: VecDeque::new(),
            next: Instant::now(),
            follows: false,
        }
    }
}

impl Film {
    const LENGTH: usize = 4;
    /// Enough to see what moved, not to read it.
    const WIDTH: u32 = 512;
    const EVERY: Duration = Duration::from_secs(1);
    /// A model that starts to answer in this time can follow, and one that
    /// needs [`Self::SLOW`] no longer does.
    const QUICK: Duration = Duration::from_secs(5);
    const SLOW: Duration = Duration::from_secs(10);

    /// The model took `time` to its first step.
    pub(super) fn timed(&mut self, time: Duration) {
        self.follows = time
            < if self.follows {
                Self::SLOW
            } else {
                Self::QUICK
            };
        if !self.follows {
            self.pictures.clear();
        }
    }

    /// Takes the next picture if it is time. One that shows nothing new is
    /// left out, and slow ones are taken less often.
    pub(super) fn roll(&mut self, desktop: &impl DesktopClient) {
        let begun = Instant::now();
        if !self.follows || begun < self.next {
            return;
        }
        if let Ok(picture) = desktop.screenshot_clean(Self::WIDTH) {
            if self.pictures.back() != Some(&picture.png_base64) {
                self.pictures.push_back(picture.png_base64);
            }
            if self.pictures.len() > Self::LENGTH {
                self.pictures.pop_front();
            }
        }
        self.next = Instant::now() + Self::EVERY.max(begun.elapsed() * 5);
    }

    /// The pictures, oldest first.
    pub(super) fn pictures(&self) -> Vec<String> {
        self.pictures.iter().cloned().collect()
    }
}
