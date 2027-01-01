//! The Bluetooth page's state, apart from how it is drawn: what BlueZ last
//! said and the job running now, read and run on worker threads.

use derisk_words::t;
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
        .output()
        .map_err(|e| t!("cannot run %{argv}: %{error}", argv = argv[0], error = e))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status.success() {
        Ok(text)
    } else {
        // bluetoothctl says why on its last line, such as "Failed to pair:
        // org.bluez.Error.AuthenticationFailed".
        let said = text.lines().rev().map(str::trim).find(|l| !l.is_empty());
        let stderr = String::from_utf8_lossy(&out.stderr);
        Err(said
            .or_else(|| BluetoothUi::complaint(&stderr))
            .map_or_else(|| t!("%{argv} failed", argv = argv[0]), str::to_owned))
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
            &list(&["devices", t!("Paired")]),
            &list(&["devices", t!("Connected")]),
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
    /// Why LosOS's own bluetoothctl never got as far as BlueZ, such as
    /// "Bluetooth is off": the first line of its `stderr`, without the marks
    /// of an error report ("Error:   × ..."). The causes under it are for
    /// developers.
    fn complaint(stderr: &str) -> Option<&str> {
        stderr
            .lines()
            .map(|line| line.trim_start_matches("Error:").trim_start())
            .map(|line| line.strip_prefix("× ").unwrap_or(line).trim())
            .find(|line| !line.is_empty())
    }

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

#[cfg(test)]
mod tests {
    use super::*;

    /// What a bluetoothctl that runs `script` and fails is reported as.
    fn failure(script: &str) -> String {
        output(&["sh", "-c", script].map(str::to_owned)).unwrap_err()
    }

    #[test]
    fn a_failure_says_why() {
        assert_eq!(
            failure("echo Attempting; echo 'Failed to pair: No'; echo noise >&2; exit 1"),
            "Failed to pair: No"
        );
        assert_eq!(
            failure("echo 'Bluetooth is off' >&2; exit 1"),
            "Bluetooth is off"
        );
        let report = "printf 'Error:   × cannot reach the Bluetooth machine\\n  \
                      ╰─▶ No such file or directory\\n' >&2; exit 1";
        assert_eq!(failure(report), "cannot reach the Bluetooth machine");
        assert_eq!(failure("exit 1"), "sh failed");
    }
}
