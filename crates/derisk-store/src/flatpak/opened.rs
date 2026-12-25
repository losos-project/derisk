//! An app being opened: `flatpak run`, waited for as long as the app runs.

use std::{
    ffi::OsStr,
    fs::{File, OpenOptions},
    io::{Read, Seek, SeekFrom},
    process::{Child, Command, Stdio},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use super::{Failed, failure};

/// How soon an app that fails has failed to open. One that ends with an
/// error later was open, and has told the person itself.
const SOON: Duration = Duration::from_secs(10);

/// How much of what it printed last is read for the reason.
const TAIL: u64 = 4096;

pub(super) struct Opened {
    child: Child,
    errors: Option<File>,
    since: Instant,
}

impl Opened {
    /// Runs app `id` with flatpak at `program`.
    pub(super) fn start(program: &OsStr, id: &str) -> Result<Self, String> {
        let errors = Self::errors().ok();
        let stderr = errors.as_ref().and_then(|file| file.try_clone().ok());
        let child = Command::new(program)
            .args(["run", id])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(stderr.map_or_else(Stdio::null, Stdio::from))
            .spawn()
            .map_err(|e| format!("Could not run flatpak: {e}"))?;
        Ok(Self {
            child,
            errors,
            since: Instant::now(),
        })
    }

    /// Where flatpak and the app print their errors: a file with no name.
    /// The app outlives the store, and a pipe nobody reads any more would
    /// end it at the next line it printed.
    fn errors() -> std::io::Result<File> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let name = format!(
            "derisk-store-{}-{}",
            std::process::id(),
            now.unwrap_or_default().as_nanos()
        );
        let path = std::env::temp_dir().join(name);
        let file = OpenOptions::new()
            .read(true)
            .append(true)
            .create_new(true)
            .open(&path)?;
        std::fs::remove_file(path)?;
        Ok(file)
    }

    /// Waits for the app to end, so it does not stay behind as a zombie,
    /// and tells `failed` when it never opened.
    pub(super) fn watch(mut self, failed: Failed) {
        let ended = self.child.wait();
        if self.since.elapsed() < SOON
            && let Ok(status) = ended
            && !status.success()
        {
            let said = self.said().unwrap_or_default();
            failed(if said.trim().is_empty() {
                format!("it ended at once, with {status}")
            } else {
                failure(&said, "")
            });
        }
    }

    /// The last of what it printed.
    fn said(&mut self) -> Option<String> {
        let file = self.errors.as_mut()?;
        let from = file.metadata().ok()?.len().saturating_sub(TAIL);
        file.seek(SeekFrom::Start(from)).ok()?;
        let mut bytes = Vec::new();
        file.take(TAIL).read_to_end(&mut bytes).ok()?;
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }
}
