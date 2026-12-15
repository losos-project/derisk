//! The Bluetooth page's state, apart from how it is drawn: what BlueZ last
//! said and the job running now, read and run on worker threads.

use std::{
    process::{Command, Stdio},
    sync::mpsc,
};

use super::{Adapter, Device, Job, WAIT, bluetoothctl, merge, parse_show};

/// What was last read from BlueZ.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Snapshot {
    /// `None` without an adapter, or without bluetoothd.
    pub adapter: Option<Adapter>,
    /// Every device BlueZ knows, paired ones first.
    pub devices: Vec<Device>,
}

pub(crate) fn output(argv: &[String]) -> Result<String, String> {
    let out = Command::new(&argv[0])
        .args(&argv[1..])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map_err(|e| format!("cannot run {}: {e}", argv[0]))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status.success() {
        Ok(text)
    } else {
        // bluetoothctl says why on its last line, such as "Failed to pair:
        // org.bluez.Error.AuthenticationFailed".
        Err(text
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .map_or_else(|| format!("{} failed", argv[0]), |l| l.trim().to_owned()))
    }
}

pub(crate) fn read() -> Snapshot {
    let list = |args: &[&str]| output(&bluetoothctl(WAIT, args)).unwrap_or_default();
    let adapter = parse_show(&list(&["show"]));
    if adapter.is_none() {
        return Snapshot::default();
    }
    Snapshot {
        adapter,
        devices: merge(
            &list(&["devices"]),
            &list(&["devices", "Paired"]),
            &list(&["devices", "Connected"]),
        ),
    }
}

/// What a worker thread sends back.
pub(crate) enum Event {
    Read(Snapshot),
    Done(Result<(), String>),
}

/// The page's state: what BlueZ last said, and the job running now.
#[derive(Debug, Default)]
pub struct BluetoothUi {
    pub(crate) snapshot: Option<Snapshot>,
    pub(crate) reading: Option<mpsc::Receiver<Event>>,
    pub(crate) running: Option<(String, mpsc::Receiver<Event>)>,
    pub(crate) status: Option<String>,
}

impl BluetoothUi {
    /// Reads the adapter and its devices again, off the calling thread.
    pub fn refresh(&mut self) {
        let (tx, rx) = mpsc::channel();
        derisk_sys::thread::detach(move || {
            let _ = tx.send(Event::Read(read()));
        });
        self.reading = Some(rx);
    }

    /// Starts `job` off the calling thread, then reads again.
    pub fn run(&mut self, job: Job) {
        let (tx, rx) = mpsc::channel();
        let label = job.label.clone();
        derisk_sys::thread::detach(move || {
            let done = job.steps.iter().try_for_each(|argv| output(argv).map(drop));
            let _ = tx.send(Event::Done(done));
        });
        self.status = None;
        self.running = Some((label, rx));
    }

    /// Takes in what the worker threads have finished.
    pub fn poll(&mut self) {
        if let Some(rx) = &self.reading
            && let Ok(Event::Read(snapshot)) = rx.try_recv()
        {
            self.snapshot = Some(snapshot);
            self.reading = None;
        }
        if let Some((label, rx)) = &self.running
            && let Ok(Event::Done(result)) = rx.try_recv()
        {
            self.status = match result {
                Ok(()) => None,
                Err(e) => Some(format!("{label}: {e}")),
            };
            self.running = None;
            self.refresh();
        }
    }
}

impl BluetoothUi {
    /// What BlueZ last said, once it has said anything.
    #[must_use]
    pub fn snapshot(&self) -> Option<&Snapshot> {
        self.snapshot.as_ref()
    }

    /// Whether a read is on its way.
    #[must_use]
    pub fn reading(&self) -> bool {
        self.reading.is_some()
    }

    /// The label of the job running now.
    #[must_use]
    pub fn running(&self) -> Option<&str> {
        self.running.as_ref().map(|(label, _)| label.as_str())
    }

    /// What went wrong in the last job, if anything.
    #[must_use]
    pub fn status(&self) -> Option<&str> {
        self.status.as_deref()
    }
}
