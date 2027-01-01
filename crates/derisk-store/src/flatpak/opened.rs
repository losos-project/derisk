//! An app being opened: `flatpak run`, waited for as long as the app runs.

use derisk_words::t;
use std::{
    ffi::OsStr,
    process::{Child, Command, Stdio},
    sync::mpsc::Receiver,
    time::{Duration, Instant},
};

use super::{Failed, failure, program::Program};

/// How soon an app that fails has failed to open. One that ends with an
/// error later was open, and has told the person itself.
const SOON: Duration = Duration::from_secs(10);

/// How long the reason may take to come once it has ended. Something it
/// started may still hold its errors open.
const REST: Duration = Duration::from_secs(1);

pub(super) struct Opened {
    child: Child,
    errors: Option<(Child, Receiver<Vec<u8>>)>,
    since: Instant,
}

impl Opened {
    /// Runs app `id` with flatpak at `program`.
    pub(super) fn start(program: &OsStr, id: &str) -> Result<Self, String> {
        let mut errors = Self::errors();
        let stderr = errors.as_mut().and_then(|tail| tail.stdin.take());
        let child = Command::new(program)
            .args(["run", id])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(stderr.map_or_else(Stdio::null, Stdio::from))
            .spawn()
            .map_err(|e| t!("It could not be opened: %{error}", error = e))?;
        Ok(Self {
            child,
            errors: errors.map(|mut tail| {
                let said = Program::read(tail.stdout.take());
                (tail, said)
            }),
            since: Instant::now(),
        })
    }

    /// Where flatpak and the app print their errors: to a `tail`, which
    /// keeps the last of them and forgets the rest. The app outlives the
    /// store, and so does this: a pipe nobody reads would end the app at
    /// the next line it printed, and a file would grow for as long as it runs.
    fn errors() -> Option<Child> {
        Command::new("tail")
            .args(["-c", "4096"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()
    }

    /// Waits for the app to end, so it does not stay behind as a zombie,
    /// and tells `failed` when it never opened.
    pub(super) fn watch(mut self, failed: Failed) {
        let ended = self.child.wait();
        if self.since.elapsed() < SOON
            && let Ok(status) = ended
            && !status.success()
        {
            let said = self.said();
            failed(if said.trim().is_empty() {
                t!("it ended at once, with %{status}", status)
            } else {
                failure(&said, "")
            });
        }
        if let Some((mut tail, _)) = self.errors {
            let _ = tail.wait();
        }
    }

    /// The last of what it printed.
    fn said(&self) -> String {
        let mut said = Vec::new();
        if let Some((_, errors)) = &self.errors {
            while let Ok(chunk) = errors.recv_timeout(REST) {
                said.extend(chunk);
            }
        }
        String::from_utf8_lossy(&said).into_owned()
    }
}
