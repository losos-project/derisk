//! Encrypted DNS's state, apart from how it is drawn: what `losos-adblock
//! encrypted-dns status` last said, and the change in progress, run on
//! worker threads.

use std::{
    process::{Command, Stdio},
    sync::mpsc,
};

use super::{Mode, STATUS_ARGV, Status, parse_status, set_argv};

/// The section's state.
#[derive(Debug, Default)]
pub struct EncryptedDnsUi {
    /// `Some(None)` once it is known this system has no such setting.
    pub(crate) status: Option<Option<Status>>,
    reading: Option<mpsc::Receiver<Option<Status>>>,
    /// What it is being set to, while polkit asks and the unit runs.
    pub(crate) switching: Option<(Mode, mpsc::Receiver<Result<String, String>>)>,
    pub(crate) error: Option<String>,
}

impl EncryptedDnsUi {
    fn refresh(&mut self) {
        let (tx, rx) = mpsc::channel();
        derisk_sys::thread::detach(move || {
            let _ = tx.send(stdout(&STATUS_ARGV).ok().and_then(|o| parse_status(&o)));
        });
        self.reading = Some(rx);
    }

    /// Sets encrypted DNS to `mode`, off the calling thread.
    pub fn switch(&mut self, mode: Mode) {
        let (tx, rx) = mpsc::channel();
        derisk_sys::thread::detach(move || {
            let argv = set_argv(mode);
            let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
            let _ = tx.send(stdout(&argv));
        });
        self.error = None;
        self.switching = Some((mode, rx));
    }

    /// Takes in the worker's answers, and reads when it has not yet.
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
        if self.status.is_none() && self.reading.is_none() {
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
