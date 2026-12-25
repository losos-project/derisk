//! When: which flow, and how far through it.

use derisk_nearest::Nearest;

/// Which screens are shown.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum Flow {
    /// Installing the system.
    #[default]
    Install,
    /// The first boot's questions.
    Setup,
}

/// How far through a flow someone is. Both flows ask on their first five
/// pages, work on the sixth and are done on the seventh.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Moment {
    /// Which flow.
    pub flow: Flow,
    /// The page, 0 to 6, and on the way from one to the next, or while the
    /// work goes on, somewhere between two.
    pub at: f32,
    /// Counts up about eight times a second, for what never stands still.
    pub beat: u32,
    /// Whether the work failed.
    pub failed: bool,
}

/// The pages a scene tells apart.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stop {
    /// The last page that asks something.
    Asked = 4,
    /// The work.
    Working = 5,
    /// The end.
    Done = 6,
}

impl Stop {
    /// Where it is among a [`Moment`]'s pages.
    #[must_use]
    pub fn at(self) -> f32 {
        f32::from(self as u8)
    }
}

impl Moment {
    /// How far the work has come, 0 before it and 1 after it.
    #[must_use]
    pub fn worked(&self) -> f32 {
        (self.at - Stop::Working.at()).clamp(0.0, 1.0)
    }

    /// Whether the work is going on.
    #[must_use]
    pub fn working(&self) -> bool {
        self.at >= Stop::Working.at() && self.at < Stop::Done.at()
    }

    /// The page it is on, or has begun to leave.
    #[must_use]
    pub fn page(&self) -> usize {
        self.at.floor().nearest()
    }

    /// How far through a round of `beats` it is, 0 to 1.
    #[must_use]
    pub fn round(&self, beats: u16) -> f32 {
        let beat: f32 = (self.beat % u32::from(beats)).nearest();
        beat / f32::from(beats)
    }

    /// A wave between -1 and 1 that comes round every `beats`.
    #[must_use]
    pub fn sway(&self, beats: u16) -> f32 {
        (self.round(beats) * std::f32::consts::TAU).sin()
    }
}
