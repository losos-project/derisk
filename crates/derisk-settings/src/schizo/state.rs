//! Schizo mode's state, apart from how it is drawn: what `losos-schizo
//! status` last said, and the switch in progress, run on worker threads.

use std::{
    process::{Command, Stdio},
    sync::mpsc,
    time::{Duration, Instant},
};

use super::{STATUS_ARGV, Status, parse_status, set_argv};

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
            let _ = tx.send(stdout(&STATUS_ARGV).ok().and_then(|o| parse_status(&o)));
        });
        self.reading = Some(rx);
        self.read_at = Some(Instant::now());
    }

    /// Turns schizo mode on or off, off the calling thread.
    pub fn switch(&mut self, on: bool) {
        let (tx, rx) = mpsc::channel();
        derisk_sys::thread::detach(move || {
            let argv = set_argv(on);
            let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
            let _ = tx.send(stdout(&argv));
        });
        self.error = None;
        self.switching = Some((on, rx));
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
        if self.reading.is_none() && self.switching.is_none() && stale && known {
            self.refresh();
        }
    }
}

fn stdout(argv: &[&str]) -> Result<String, String> {
    let out = Command::new(argv[0])
        .args(&argv[1..])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("cannot run {}: {e}", argv[0]))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        Err(err
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .map_or_else(|| format!("{} failed", argv[0]), |l| l.trim().to_owned()))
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
