//! Saving the choices, a command at a time, on a thread of its own.

use std::{
    sync::mpsc::{self, Receiver},
    thread,
    time::Duration,
};

use crate::{Task, apply};

/// What the thread says as it works.
enum Progress {
    Started(usize),
    Failed(usize, String),
    Done,
}

/// The commands being run and how far they got.
pub struct Applying {
    /// The commands, in order.
    pub tasks: Vec<Task>,
    /// The one running, or the one that failed.
    pub current: usize,
    /// Set for good on a failure; the person goes back to fix the account.
    pub failed: bool,
    /// Why, in the failing command's words.
    pub error: Option<String>,
    /// Whether every command succeeded.
    pub done: bool,
    events: Receiver<Progress>,
}

impl Applying {
    /// Starts running `tasks`. With `dry_run` nothing runs: each only waits
    /// a moment, to try the pages.
    #[must_use]
    pub fn start(tasks: Vec<Task>, dry_run: bool) -> Self {
        let (tx, events) = mpsc::channel();
        let run = tasks.clone();
        thread::spawn(move || {
            for (i, task) in run.iter().enumerate() {
                let _ = tx.send(Progress::Started(i));
                if dry_run {
                    thread::sleep(Duration::from_millis(600));
                    continue;
                }
                if let Err(e) = apply::execute(task) {
                    let _ = tx.send(Progress::Failed(i, e));
                    return;
                }
            }
            let _ = tx.send(Progress::Done);
        });
        Self {
            tasks,
            current: 0,
            failed: false,
            error: None,
            done: false,
            events,
        }
    }

    /// Takes in what the thread has said since the last call.
    pub fn poll(&mut self) {
        while let Ok(event) = self.events.try_recv() {
            match event {
                Progress::Started(i) => self.current = i,
                Progress::Failed(i, e) => {
                    self.current = i;
                    self.failed = true;
                    self.error = Some(e);
                }
                Progress::Done => {
                    self.current = self.tasks.len();
                    self.done = true;
                }
            }
        }
    }
}
