//! One app that waits.

use std::time::{Duration, Instant, SystemTime};

/// How long the session gives things.
#[derive(Clone, Copy)]
pub(super) enum Wait {
    /// After signing in, opening or closing an app: the computer is busy.
    Busy,
    /// For an app to have drawn nothing new since: it is finished.
    Settled,
    /// For an app that never stops drawing.
    Restless,
    /// For an app to have a window at all.
    Window,
    /// Before an app that had none is tried again.
    Retry,
}

impl Wait {
    pub(super) const fn time(self) -> Duration {
        Duration::from_secs(match self {
            Self::Busy => 8,
            Self::Settled => 2,
            Self::Restless => 10,
            Self::Window => 60,
            Self::Retry => 3600,
        })
    }
}

/// How far a readied app is.
#[derive(Clone, Debug)]
pub(super) enum Stage {
    Starting,
    Drawing {
        first: Instant,
        last: Instant,
    },
    Frozen,
    /// Frozen, and its memory compressed.
    Squeezed,
}

/// An app that was opened and that nobody sees.
#[derive(Clone, Debug)]
pub struct Waiting {
    /// Its desktop file ID.
    pub app: String,
    /// The systemd unit it runs in.
    pub unit: String,
    /// The process its windows come from, once it has one.
    pub process: Option<u32>,
    since: (Instant, SystemTime),
    pub(super) stage: Stage,
}

impl Waiting {
    /// `app`, just started in `unit`.
    pub(super) fn new(app: &str, unit: String, now: Instant) -> Self {
        Self {
            app: app.to_owned(),
            unit,
            process: None,
            since: (now, SystemTime::now()),
            stage: Stage::Starting,
        }
    }

    /// One of its windows drew.
    pub(super) fn drew(&mut self, now: Instant) {
        let first = match self.stage {
            Stage::Drawing { first, .. } => first,
            Stage::Starting | Stage::Frozen | Stage::Squeezed => now,
        };
        self.stage = Stage::Drawing { first, last: now };
    }

    /// Whether it should have had a window by now.
    pub(super) fn is_overdue(&self, now: Instant) -> bool {
        now.duration_since(self.since.0) >= Wait::Window.time()
    }

    /// When it was opened, by the clock files are dated with.
    #[must_use]
    pub const fn opened(&self) -> SystemTime {
        self.since.1
    }

    /// Whether it drew its window, so that showing it is all that is left.
    #[must_use]
    pub const fn is_drawn(&self) -> bool {
        !matches!(self.stage, Stage::Starting)
    }

    pub(super) const fn is_frozen(&self) -> bool {
        matches!(self.stage, Stage::Frozen | Stage::Squeezed)
    }

    pub(super) fn is_finished(&self, now: Instant) -> bool {
        let Stage::Drawing { first, last } = self.stage else {
            return false;
        };
        now.duration_since(last) >= Wait::Settled.time()
            || now.duration_since(first) >= Wait::Restless.time()
    }
}
