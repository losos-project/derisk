//! Encrypted DNS's state, apart from how it is drawn: what `losos-adblock
//! encrypted-dns status` last said, and the change in progress, run on
//! worker threads.

use std::{
    sync::mpsc,
    time::{Duration, Instant},
};

use super::{Mode, STATUS_ARGV, Status, parse_status, set_argv};
use crate::admin::Program;

/// How often the status is read again while the page is shown: a VPN or an
/// edge set elsewhere puts encrypted DNS aside too.
const REFRESH: Duration = Duration::from_secs(10);

/// The section's state.
#[derive(Debug, Default)]
pub struct EncryptedDnsUi {
    /// `Some(None)` once it is known this system has no such setting.
    pub(crate) status: Option<Option<Status>>,
    read_at: Option<Instant>,
    reading: Option<mpsc::Receiver<Option<Status>>>,
    /// What it is being set to, while polkit asks and the unit runs.
    pub(crate) switching: Option<(Mode, mpsc::Receiver<Result<String, String>>)>,
    pub(crate) error: Option<String>,
}

impl EncryptedDnsUi {
    /// Reads where it stands, off the calling thread.
    pub fn refresh(&mut self) {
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

    /// Sets encrypted DNS to `mode`, off the calling thread.
    pub fn switch(&mut self, mode: Mode) {
        let (tx, rx) = mpsc::channel();
        derisk_sys::thread::detach(move || {
            let argv = set_argv(mode);
            let _ = tx.send(Program::stdout(&argv));
        });
        self.error = None;
        self.switching = Some((mode, rx));
    }

    /// Takes in the worker's answers, and reads again when the last read
    /// is old.
    pub fn poll(&mut self) {
        if let Some((_, rx)) = &self.switching
            && let Ok(done) = rx.try_recv()
        {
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
        if self.reading.is_none() && stale && known {
            self.refresh();
        }
    }
}

impl EncryptedDnsUi {
    /// Where encrypted DNS stands; `None` until read, and on a system
    /// without it.
    #[must_use]
    pub fn status(&self) -> Option<&Status> {
        self.status.as_ref()?.as_ref()
    }

    /// What it is being set to, while that runs.
    #[must_use]
    pub fn switching(&self) -> Option<Mode> {
        self.switching.as_ref().map(|(mode, _)| *mode)
    }

    /// Why the last change failed.
    #[must_use]
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_status_already_known_is_read_again() {
        let mut ui = EncryptedDnsUi {
            status: Some(parse_status("on\n")),
            read_at: Some(Instant::now()),
            ..EncryptedDnsUi::default()
        };
        ui.poll();
        assert!(ui.reading.is_none(), "read a moment ago");
        ui.refresh();
        assert!(ui.reading.is_some());

        ui.reading = None;
        ui.read_at = Instant::now().checked_sub(REFRESH);
        ui.poll();
        assert!(ui.reading.is_some(), "the last read is old");
    }
}
