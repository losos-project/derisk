//! The System page's state: what the system last said, and the requests
//! on their worker threads.

use std::sync::mpsc;

use super::{
    CADENCE_ARGV, Cadence, Check, REPORT_ARGV, RESET_ARGV, Reset, SECURE_BOOT_ARGV, SecureBoot,
    parse_cadence, parse_report, parse_reset, parse_secure_boot, set_cadence_argv, varlink,
};
use crate::admin::Program;

/// What the system said when last read.
#[derive(Clone, Debug)]
pub struct Snapshot {
    /// `None` when this system has no cadence to choose.
    pub cadence: Option<&'static str>,
    /// `None` when this system has no security service.
    pub report: Option<Vec<Check>>,
    /// `None` when this system cannot set up Secure Boot.
    pub secure_boot: Option<SecureBoot>,
    /// Whether and how the machine can be reset.
    pub reset: Reset,
}

pub(crate) fn read() -> Snapshot {
    Snapshot {
        cadence: Program::stdout(&CADENCE_ARGV)
            .ok()
            .and_then(|o| parse_cadence(&o)),
        report: Program::stdout(&REPORT_ARGV)
            .ok()
            .and_then(|j| parse_report(&j)),
        secure_boot: Program::stdout(&SECURE_BOOT_ARGV)
            .ok()
            .and_then(|j| parse_secure_boot(&j)),
        reset: parse_reset(
            &varlink("CanRequestFactoryReset"),
            &varlink("GetFactoryResetMode"),
        ),
    }
}

/// The page's state.
#[derive(Debug, Default)]
pub struct SystemUi {
    pub(crate) snapshot: Option<Snapshot>,
    pub(crate) reading: Option<mpsc::Receiver<Snapshot>>,
    /// The reset's confirmation is showing.
    pub(crate) confirm: bool,
    pub(crate) resetting: Option<mpsc::Receiver<Result<String, String>>>,
    pub(crate) error: Option<String>,
    /// The cadence whose question is open.
    choosing: Option<&'static Cadence>,
    /// The cadence being switched to, while polkit asks and the unit runs.
    pub(crate) switching: Option<(&'static str, mpsc::Receiver<Result<String, String>>)>,
    pub(crate) cadence_error: Option<String>,
    /// A Secure Boot step running: enrolling, cancelling or restarting.
    pub(crate) securing: Option<mpsc::Receiver<Result<String, String>>>,
    pub(crate) secure_error: Option<String>,
}

impl SystemUi {
    /// Asks whether to follow `cadence`, or with `None` no longer does.
    pub fn choose(&mut self, cadence: Option<&'static Cadence>) {
        self.choosing = cadence;
    }

    /// The cadence whose question is open.
    #[must_use]
    pub fn choosing(&self) -> Option<&'static Cadence> {
        self.choosing
    }

    pub(crate) fn refresh(&mut self) {
        let (tx, rx) = mpsc::channel();
        derisk_sys::thread::detach(move || {
            let _ = tx.send(read());
        });
        self.reading = Some(rx);
    }

    pub(crate) fn reset(&mut self) {
        let (tx, rx) = mpsc::channel();
        derisk_sys::thread::detach(move || {
            let _ = tx.send(Program::stdout(&RESET_ARGV));
        });
        self.error = None;
        self.resetting = Some(rx);
    }

    pub(crate) fn switch(&mut self, cadence: &'static str) {
        let (tx, rx) = mpsc::channel();
        derisk_sys::thread::detach(move || {
            let argv = set_cadence_argv(cadence);
            let _ = tx.send(Program::stdout(&argv));
        });
        self.cadence_error = None;
        self.choosing = None;
        self.switching = Some((cadence, rx));
    }

    pub(crate) fn secure(&mut self, argv: &'static [&'static str]) {
        let (tx, rx) = mpsc::channel();
        derisk_sys::thread::detach(move || {
            let _ = tx.send(Program::stdout(argv));
        });
        self.secure_error = None;
        self.securing = Some(rx);
    }

    pub(crate) fn poll(&mut self) {
        if let Some(rx) = &self.securing
            && let Ok(done) = rx.try_recv()
        {
            // Read back: the request is shim's variables, not this page's.
            self.secure_error = done.err();
            self.securing = None;
            self.refresh();
        }
        if let Some((_, rx)) = &self.switching
            && let Ok(done) = rx.try_recv()
        {
            // Read back rather than assumed: the file is what updates use.
            self.cadence_error = done.err();
            self.switching = None;
            self.refresh();
        }
        if let Some(rx) = &self.reading
            && let Ok(snapshot) = rx.try_recv()
        {
            self.snapshot = Some(snapshot);
            self.reading = None;
        }
        if let Some(rx) = &self.resetting
            && let Ok(done) = rx.try_recv()
        {
            // On success the machine is restarting; refreshing shows the
            // reset as pending until it does.
            self.error = done.err();
            self.resetting = None;
            self.confirm = false;
            self.refresh();
        }
    }
}
