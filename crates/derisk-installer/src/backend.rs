//! The program that installs, and the lines it speaks.

use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
};

use derisk_install::install::{self, Event, Request};
use tracing::error;

/// A running backend: requests go to its stdin, events come from its stdout.
pub struct Backend {
    child: Child,
    stdin: ChildStdin,
    events: Receiver<Option<Event>>,
}

impl Backend {
    /// Starts `argv`, reading its events on a thread of their own.
    ///
    /// # Errors
    ///
    /// Returns why the program could not be started.
    pub fn start(argv: &[String]) -> Result<Self, String> {
        let (program, arguments) = argv.split_first().ok_or("no backend command")?;
        let mut child = Command::new(program)
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| format!("cannot start {program}: {e}"))?;
        let stdin = child.stdin.take().ok_or("no stdin")?;
        let stdout = child.stdout.take().ok_or("no stdout")?;
        let (tx, events) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                if let Some(event) = install::parse_event(&line)
                    && tx.send(Some(event)).is_err()
                {
                    return;
                }
            }
            // The backend is gone.
            let _ = tx.send(None);
        });
        Ok(Self {
            child,
            stdin,
            events,
        })
    }

    /// Sends one request.
    pub fn send(&mut self, request: &Request) {
        if let Err(e) = self
            .stdin
            .write_all(install::request_line(request).as_bytes())
            .and_then(|()| self.stdin.flush())
        {
            error!("cannot reach the backend: {e}");
        }
    }

    /// The next event, `Some(None)` once the backend is gone, `None` when
    /// nothing has come.
    #[must_use]
    pub fn next(&self) -> Option<Option<Event>> {
        self.events.try_recv().ok()
    }
}

impl Drop for Backend {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
