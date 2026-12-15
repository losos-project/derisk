//! Running the apps an agent builds.
//!
//! A preview is an ordinary program: the app the agent just built, started
//! as a client of its own, so it opens a window the compositor places like
//! any other. The Agent keeps the process, its status and the last lines it
//! wrote to stderr, and can stop or restart it.

// The app is spawned and left to run; its stderr is read on a thread of its
// own, so nothing here waits on a process from the UI thread.
#![allow(clippy::disallowed_methods)]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod source;

pub use source::PreviewSource;

use std::{
    collections::VecDeque,
    io::{BufRead, BufReader},
    process::{Child, Stdio},
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, Instant},
};

/// How many of an app's last stderr lines are kept.
const STDERR_LINES: usize = 200;

/// How a preview is doing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PreviewStatus {
    /// The app is running.
    Running,
    /// The app is gone, and why.
    Exited {
        /// An exit status, or what went wrong.
        message: String,
    },
}

#[derive(Default)]
struct Shared {
    stderr: VecDeque<String>,
}

/// A running app.
pub struct Preview {
    source: PreviewSource,
    child: Child,
    shared: Arc<Mutex<Shared>>,
    started: Instant,
}

impl Preview {
    /// Starts `source`; `wake` is called from another thread whenever the
    /// app writes a line to stderr or closes it, so a window can redraw.
    ///
    /// # Errors
    ///
    /// Returns an error when the program cannot be started.
    pub fn spawn(source: PreviewSource, wake: impl Fn() + Send + 'static) -> std::io::Result<Self> {
        let mut child = source
            .command()?
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?;
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| std::io::Error::other("no stderr"))?;
        let shared = Arc::new(Mutex::new(Shared::default()));
        let kept = shared.clone();
        std::thread::Builder::new()
            .name("preview-stderr".into())
            .spawn(move || {
                for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                    let mut shared = lock(&kept);
                    if shared.stderr.len() == STDERR_LINES {
                        shared.stderr.pop_front();
                    }
                    shared.stderr.push_back(line);
                    drop(shared);
                    wake();
                }
                wake();
            })?;
        Ok(Self {
            source,
            child,
            shared,
            started: Instant::now(),
        })
    }

    /// What was started.
    #[must_use]
    pub fn source(&self) -> &PreviewSource {
        &self.source
    }

    /// How long ago the app was started.
    #[must_use]
    pub fn uptime(&self) -> Duration {
        self.started.elapsed()
    }

    /// Whether the app still runs.
    pub fn status(&mut self) -> PreviewStatus {
        match self.child.try_wait() {
            Ok(None) => PreviewStatus::Running,
            Ok(Some(exit)) => PreviewStatus::Exited {
                message: format!("exited with {exit}"),
            },
            Err(error) => PreviewStatus::Exited {
                message: error.to_string(),
            },
        }
    }

    /// The last lines the app wrote to stderr.
    #[must_use]
    pub fn stderr(&self) -> Vec<String> {
        lock(&self.shared).stderr.iter().cloned().collect()
    }

    /// Ends the app, if it still runs.
    pub fn stop(&mut self) {
        self.child.kill().ok();
        self.child.wait().ok();
    }
}

impl Drop for Preview {
    fn drop(&mut self) {
        self.stop();
    }
}

fn lock(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell(script: &str) -> PreviewSource {
        PreviewSource::Native {
            program: "/bin/sh".into(),
            args: vec!["-c".into(), script.into()],
            cwd: None,
        }
    }

    fn wait_for_exit(preview: &mut Preview) -> PreviewStatus {
        for _ in 0..200 {
            let status = preview.status();
            if status != PreviewStatus::Running {
                return status;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        PreviewStatus::Running
    }

    #[test]
    fn stderr_is_kept_and_exit_is_reported() {
        let mut preview = Preview::spawn(shell("echo oops >&2; exit 3"), || {}).unwrap();
        assert!(matches!(
            wait_for_exit(&mut preview),
            PreviewStatus::Exited { message } if message.contains('3')
        ));
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(preview.stderr(), ["oops"]);
    }

    #[test]
    fn stopping_ends_the_app() {
        let mut preview = Preview::spawn(shell("sleep 30"), || {}).unwrap();
        assert_eq!(preview.status(), PreviewStatus::Running);
        preview.stop();
        assert_ne!(preview.status(), PreviewStatus::Running);
    }

    #[test]
    fn old_wasm_artifacts_still_parse() {
        let source: PreviewSource =
            serde_json::from_str(r#"{"kind":"wasm","component":"a.wasm","runner":"x"}"#).unwrap();
        assert_eq!(source, PreviewSource::Unsupported);
        assert!(source.command().is_err());
    }
}
