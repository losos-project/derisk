//! Schizo mode's state, apart from how it is drawn: what `losos-schizo
//! status` last said, and the switch in progress, run on worker threads.

use std::{
    sync::mpsc,
    time::{Duration, Instant},
};

use super::{
    STATUS_ARGV, Status, Tor,
    exit::Exit,
    set_argv,
    steps::{State, Step},
};
use crate::{admin::Program, found::Found};

/// How often the status is read again while the page is shown, in seconds.
#[derive(Clone, Copy)]
#[repr(u64)]
enum Refresh {
    /// While it connects, to show each step as it is done.
    Moving = 2,
    /// Once there is nothing to wait for.
    Settled = 10,
}

/// How long nothing may move before the page says that it takes too long, in
/// seconds.
#[derive(Clone, Copy)]
#[repr(u64)]
enum Patience {
    /// For any step.
    Usual = 90,
    /// For the start of a gateway without hardware virtualization.
    Emulated = 900,
}

/// The section's state.
#[derive(Debug, Default)]
pub struct SchizoUi {
    pub(crate) status: Found<Status>,
    read_at: Option<Instant>,
    /// When the status was last another one.
    moved_at: Option<Instant>,
    reading: Option<mpsc::Receiver<Option<Status>>>,
    exit: Exit,
    /// What it is being turned to, while polkit asks and the unit runs.
    pub(crate) switching: Option<(bool, mpsc::Receiver<Result<String, String>>)>,
    pub(crate) error: Option<String>,
}

impl SchizoUi {
    fn refresh(&mut self) {
        let (tx, rx) = mpsc::channel();
        derisk_sys::thread::detach(move || {
            let _ = tx.send(
                Program::stdout(&STATUS_ARGV)
                    .ok()
                    .and_then(|o| Status::read(&o)),
            );
        });
        self.reading = Some(rx);
        self.read_at = Some(Instant::now());
    }

    /// Turns schizo mode on or off, off the calling thread.
    pub fn switch(&mut self, on: bool) {
        let (tx, rx) = mpsc::channel();
        derisk_sys::thread::detach(move || {
            let argv = set_argv(on);
            let _ = tx.send(Program::stdout(&argv));
        });
        self.error = None;
        self.switching = Some((on, rx));
    }

    /// Takes in the worker's answers, and reads again when the last read
    /// is old. Whether a switch has just ended.
    pub fn poll(&mut self) -> bool {
        let mut switched = false;
        if let Some((_, rx)) = &self.switching
            && let Ok(done) = rx.try_recv()
        {
            switched = true;
            // Read back rather than assumed.
            self.error = done.err();
            self.switching = None;
            self.refresh();
        }
        if let Some(rx) = &self.reading
            && let Ok(status) = rx.try_recv()
        {
            self.reading = None;
            if self.status.get() != status.as_ref() {
                self.moved_at = Some(Instant::now());
            }
            self.status = Found::from(status);
        }
        let through = self
            .status()
            .is_some_and(|status| status.on && status.tor == Tor::Connected);
        // An older LosOS has no such check.
        let checks = self.status().is_some_and(|status| status.booted.is_some());
        self.exit.poll(through && checks);
        let moving = self.switching.is_some() || self.status().is_some_and(|s| s.on && !through);
        let pace = if moving {
            Refresh::Moving
        } else {
            Refresh::Settled
        };
        let stale = self
            .read_at
            .is_none_or(|at| at.elapsed() >= Duration::from_secs(pace as u64));
        if self.reading.is_none() && stale && !matches!(self.status, Found::Missing) {
            self.refresh();
        }
        switched
    }

    /// What is done and what is left, once schizo mode is on.
    #[must_use]
    pub fn steps(&self) -> Vec<Step> {
        let Some(status) = self.status().filter(|status| status.on) else {
            return Vec::new();
        };
        let boots = status.emulated && status.booted == Some(false);
        let patience = if boots {
            Patience::Emulated
        } else {
            Patience::Usual
        };
        let late = self
            .moved_at
            .is_some_and(|at| at.elapsed() >= Duration::from_secs(patience as u64));
        let mut steps = status.steps(&self.exit, late);
        if self.switching.is_some() {
            // Not started yet, rather than stopped.
            for step in steps.iter_mut().filter(|s| s.state == State::Failed) {
                (step.state, step.detail) = (State::Waiting, None);
            }
        }
        steps
    }

    /// Whether something stopped that turning the mode on starts again.
    #[must_use]
    pub fn stopped(&self) -> bool {
        self.steps().iter().any(|step| step.state == State::Failed)
    }
}

impl SchizoUi {
    /// Where schizo mode stands; `None` until read, and on a system
    /// without it.
    #[must_use]
    pub fn status(&self) -> Option<&Status> {
        self.status.get()
    }

    /// What it is being turned to, while that runs.
    #[must_use]
    pub fn switching(&self) -> Option<bool> {
        self.switching.as_ref().map(|(on, _)| *on)
    }

    /// Why the last switch failed.
    #[must_use]
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_end_of_a_switch_is_told_once() {
        let (tx, rx) = mpsc::channel();
        let mut ui = SchizoUi {
            switching: Some((true, rx)),
            ..SchizoUi::default()
        };
        assert!(!ui.poll(), "still switching");
        tx.send(Err("refused".into())).unwrap();
        assert!(ui.poll());
        assert_eq!(ui.error(), Some("refused"));
        assert!(!ui.poll());
    }
}
