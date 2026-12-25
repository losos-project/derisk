//! Calling off what flatpak was asked to do.

use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

/// Hands out a [`Stop`] for each thing flatpak is asked to do, numbered in
/// order, so that calling off what was asked for so far never touches what
/// is asked for next.
#[derive(Clone, Debug, Default)]
pub struct Stops(Arc<Numbers>);

#[derive(Debug, Default)]
struct Numbers {
    given: AtomicU64,
    stopped: AtomicU64,
    running: AtomicUsize,
}

impl Stops {
    /// The next one.
    #[must_use]
    pub fn next(&self) -> Stop {
        self.numbered(self.0.given.fetch_add(1, Ordering::SeqCst) + 1)
    }

    /// One for what only [`Self::close`] ends.
    #[must_use]
    pub fn last(&self) -> Stop {
        self.numbered(Self::LAST)
    }

    /// One for what is always left to finish.
    #[must_use]
    pub fn never(&self) -> Stop {
        self.numbered(u64::MAX)
    }

    const LAST: u64 = u64::MAX - 1;

    fn numbered(&self, number: u64) -> Stop {
        Stop {
            number,
            numbers: self.0.clone(),
        }
    }

    /// Calls off everything asked for so far.
    pub fn stop(&self) {
        let given = self.0.given.load(Ordering::SeqCst);
        self.0.stopped.fetch_max(given, Ordering::SeqCst);
    }

    /// Calls off everything but what is left to finish, for good.
    pub fn close(&self) {
        self.0.stopped.store(Self::LAST, Ordering::SeqCst);
    }

    /// Waits until each flatpak has ended, for at most `patience`.
    pub fn ended(&self, patience: Duration) {
        let started = Instant::now();
        while self.0.running.load(Ordering::SeqCst) > 0 && started.elapsed() < patience {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

/// Whether one thing flatpak was asked to do is called off.
#[derive(Clone, Debug)]
pub struct Stop {
    number: u64,
    numbers: Arc<Numbers>,
}

impl Stop {
    /// Its number, higher than that of anything asked for before.
    #[must_use]
    pub fn number(&self) -> u64 {
        self.number
    }

    /// Whether it is called off.
    #[must_use]
    pub fn asked(&self) -> bool {
        self.numbers.stopped.load(Ordering::SeqCst) >= self.number
    }

    /// Counts a flatpak as running until what this returns is dropped, or
    /// returns `None` when it is called off already. Counted before it
    /// looks, so [`Stops::ended`] never misses one.
    #[must_use]
    pub fn running(&self) -> Option<Running> {
        self.numbers.running.fetch_add(1, Ordering::SeqCst);
        let running = Running(self.numbers.clone());
        (!self.asked()).then_some(running)
    }
}

/// One flatpak that runs.
#[derive(Debug)]
pub struct Running(Arc<Numbers>);

impl Drop for Running {
    fn drop(&mut self) {
        self.0.running.fetch_sub(1, Ordering::SeqCst);
    }
}
