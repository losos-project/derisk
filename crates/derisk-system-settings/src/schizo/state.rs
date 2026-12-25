//! Schizo mode's state, apart from how it is drawn: what `losos-schizo
//! status` last said, and the switch in progress, run on worker threads.

use std::{
    sync::mpsc,
    time::{Duration, Instant},
};

use super::{STATUS_ARGV, Status, parse_status, set_argv};
use crate::admin::Program;

/// How often the status is read again while the page is shown: often
/// enough to see Tor come through, rarely enough not to ask Tor for a
/// name every frame.
const REFRESH: Duration = Duration::from_secs(10);

/// The section's state.
#[derive(Debug, Default)]
pub struct SchizoUi {
    /// `Some(None)` once it is known this system has no schizo mode.
    pub(crate) status: Option<Option<Status>>,
    read_at: Option<Instant>,
    reading: Option<mpsc::Receiver<Option<Status>>>,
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
                    .and_then(|o| parse_status(&o)),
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
            self.status = Some(status);
            self.reading = None;
        }
        let stale = self.read_at.is_none_or(|at| at.elapsed() >= REFRESH);
        let known = !matches!(self.status, Some(None));
        if self.reading.is_none() && self.switching.is_none() && stale && known {
            self.refresh();
        }
        switched
    }
}

impl SchizoUi {
    /// Where schizo mode stands; `None` until read, and on a system
    /// without it.
    #[must_use]
    pub fn status(&self) -> Option<&Status> {
        self.status.as_ref()?.as_ref()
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
