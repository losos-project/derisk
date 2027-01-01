//! Where connections leave while schizo mode is on, as `losos-schizo check`
//! finds it: a page of the Tor Project's says whether it was asked from Tor.

use std::{
    sync::mpsc,
    time::{Duration, Instant},
};

use derisk_words::t;

use super::steps::{State, Step};
use crate::admin::Program;

/// The command that looks where a connection leaves.
pub const CHECK_ARGV: [&str; 2] = ["losos-schizo", "check"];

/// How long after an answer that settles nothing it is asked again.
const AGAIN: Duration = Duration::from_secs(30);

/// Where a connection leaves.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Leaves {
    /// At one of Tor's exits.
    Tor,
    /// At the person's own LosOS edge, which Tor led it to.
    Edge,
    /// At an address the Tor Project does not know as an exit.
    Unknown,
    /// Nowhere: there was no answer.
    Nowhere,
}

impl Leaves {
    /// Reads `losos-schizo check`: a `leaves=` line.
    #[must_use]
    pub fn read(out: &str) -> Option<Self> {
        match out.lines().find_map(|line| line.strip_prefix("leaves="))? {
            "tor" => Some(Self::Tor),
            "edge" => Some(Self::Edge),
            "nowhere" => Some(Self::Nowhere),
            _ => Some(Self::Unknown),
        }
    }

    /// Whether that is where it should leave.
    #[must_use]
    pub const fn settled(self) -> bool {
        matches!(self, Self::Tor | Self::Edge)
    }
}

/// What is known of where connections leave.
#[derive(Debug, Default)]
pub struct Exit {
    leaves: Option<Leaves>,
    asked_at: Option<Instant>,
    asking: Option<mpsc::Receiver<Option<Leaves>>>,
}

impl From<Leaves> for Exit {
    fn from(leaves: Leaves) -> Self {
        Self {
            leaves: Some(leaves),
            ..Self::default()
        }
    }
}

impl Exit {
    /// Takes in the worker's answer, and asks while that is not settled.
    /// Before Tor is `through` there is nothing to ask.
    pub(super) fn poll(&mut self, through: bool) {
        if !through {
            *self = Self::default();
            return;
        }
        if let Some(rx) = &self.asking
            && let Ok(leaves) = rx.try_recv()
        {
            self.leaves = leaves;
            self.asking = None;
            self.asked_at = Some(Instant::now());
        }
        let due = self.asked_at.is_none_or(|at| at.elapsed() >= AGAIN);
        if due && self.asking.is_none() && !self.settled() {
            let (tx, rx) = mpsc::channel();
            derisk_sys::thread::detach(move || {
                let out = Program::stdout(&CHECK_ARGV).ok();
                let _ = tx.send(out.and_then(|out| Leaves::read(&out)));
            });
            self.asking = Some(rx);
        }
    }

    /// Whether connections were seen to leave where they should.
    #[must_use]
    pub fn settled(&self) -> bool {
        self.leaves.is_some_and(Leaves::settled)
    }

    /// The last step of the list.
    pub(super) fn step(&self) -> Step {
        let (state, detail) = match self.leaves {
            None => (State::Running, None),
            Some(Leaves::Tor) => (State::Done, Some(t!("They leave through Tor."))),
            Some(Leaves::Edge) => (
                State::Done,
                Some(t!("They leave at your LosOS edge, behind Tor.")),
            ),
            Some(Leaves::Unknown) => (
                State::HeldUp,
                Some(t!("The Tor Project does not know this exit. Asking again.")),
            ),
            Some(Leaves::Nowhere) => (
                State::HeldUp,
                Some(t!("check.torproject.org does not answer. Asking again.")),
            ),
        };
        Step {
            label: t!("Check where connections leave"),
            state,
            detail: detail.map(str::to_owned),
        }
    }
}
