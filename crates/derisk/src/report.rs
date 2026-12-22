//! Reporting a problem on the desktop as an issue: a window that stopped
//! responding, a failed service, or an action that never finished.
//!
//! derisk does not write or send the report itself. It runs a reporter,
//! [`PROGRAM`] (`losos-report serve` on LosOS), and speaks JSON lines with
//! it, the protocol the installer's backend speaks for a failed install
//! ([`crate::install`]): the reporter's `hello` names where reports go, or
//! `null` when this system sends none; `report` asks it to write one for a
//! [`Problem`]; `report_send` signs in and files it.
//!
//! [`Report`] is what both show on a page: the whole text, exactly as it would be
//! sent, a field for the person's own note, and then the sign-in code with
//! a QR code for a phone, and the issue's address once it is filed. Nothing
//! is sent until the person says so.

use std::{
    io::{self, BufRead, BufReader, Write},
    process::{Child, ChildStdin, Command, Stdio},
    sync::{
        Arc,
        mpsc::{self, Receiver},
    },
    thread,
};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tracing::warn;

/// The reporter derisk runs, with `serve`.
pub const PROGRAM: &str = "losos-report";

/// What went wrong, as the reporter's `report` request names it.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Problem {
    /// A window gave no answer to the compositor's pings.
    NotResponding {
        /// The app's ID. Never its title, which is often a document's name.
        app: String,
        /// The process behind the window.
        #[serde(default)]
        pid: Option<u32>,
        /// How long it has been silent.
        seconds: u64,
    },
    /// A unit is in the failed state.
    Failed {
        /// The unit.
        unit: String,
        /// Whether it is the person's (`systemctl --user`) or the system's.
        user: bool,
    },
    /// An app's action is still running long after it should be done.
    Stuck {
        /// The app's ID.
        app: String,
        /// The action, as the app labels it.
        action: String,
        /// How long it has been running.
        seconds: u64,
        /// The process doing it.
        #[serde(default)]
        pid: Option<u32>,
    },
}

impl Problem {
    /// The reporter's `report` request for it.
    pub fn request(&self) -> Value {
        let mut request = serde_json::to_value(self).unwrap_or_default();
        request["request"] = json!("report");
        request
    }

    /// What happened, in a line, with the app called `name`.
    pub fn summary(&self, name: &str) -> String {
        match self {
            Self::NotResponding { .. } => format!("{name} stopped responding"),
            Self::Failed { unit, .. } => format!("{unit} failed"),
            Self::Stuck { action, .. } => {
                format!("{name}: \u{201c}{action}\u{201d} never finished")
            }
        }
    }
}

pub use derisk_report::{CANCEL_LINE, Event, Report, Reporting, send_line};

/// A running reporter, writing and sending one report.
pub struct Reporter {
    child: Child,
    stdin: ChildStdin,
    events: Receiver<Event>,
    /// The report it is writing: another one each time it changes, so
    /// whoever draws it can tell.
    pub report: Arc<Report>,
}

/// Starts `argv`, reading its events on a thread of their own.
fn spawn(argv: &[String]) -> io::Result<(Child, ChildStdin, Receiver<Event>)> {
    let (program, args) = argv
        .split_first()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no reporter to run"))?;
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        let _ = child.kill();
        return Err(io::Error::other("the reporter has no stdin or stdout"));
    };
    let (tx, events) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else { break };
            if let Ok(event) = serde_json::from_str::<Event>(line.trim())
                && tx.send(event).is_err()
            {
                return;
            }
        }
    });
    Ok((child, stdin, events))
}

/// `PROGRAM serve`.
pub fn command() -> Vec<String> {
    vec![PROGRAM.to_owned(), "serve".to_owned()]
}

impl Reporter {
    /// Starts `argv` (normally [`command`]) and asks it to write `problem`'s
    /// report.
    pub fn start(argv: &[String], problem: &Problem) -> io::Result<Self> {
        let (child, stdin, events) = spawn(argv)?;
        let mut reporter = Self {
            child,
            stdin,
            events,
            report: Arc::default(),
        };
        reporter.write(&format!("{}\n", problem.request()));
        Ok(reporter)
    }

    fn write(&mut self, line: &str) {
        if let Err(e) = self
            .stdin
            .write_all(line.as_bytes())
            .and_then(|()| self.stdin.flush())
        {
            warn!("cannot reach the reporter: {e}");
            let state = Reporting::Failed(format!("The reporter stopped: {e}"));
            self.change(|report| report.state = state);
        }
    }

    /// Takes in what the reporter said since the last call.
    pub fn poll(&mut self) {
        while let Ok(event) = self.events.try_recv() {
            self.change(|report| report.apply(event));
        }
    }

    fn change(&mut self, change: impl FnOnce(&mut Report)) {
        let mut report = Report::clone(&self.report);
        change(&mut report);
        self.report = Arc::new(report);
    }

    /// Whether the reporter may say something without being asked.
    #[must_use]
    pub fn busy(&self) -> bool {
        !self.report.sent() && !matches!(self.report.state, Reporting::Ready)
    }

    /// Sends the report, the person's `note` first.
    pub fn send(&mut self, note: &str) {
        self.change(|report| report.state = Reporting::Starting);
        self.write(&send_line(note));
    }

    /// Stops waiting for the sign-in.
    pub fn cancel(&mut self) {
        if self.report.sending() {
            self.write(CANCEL_LINE);
        }
    }
}

impl Drop for Reporter {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Where `argv`'s reports go, from its `hello`: `None` when this system
/// sends none, or the reporter is not installed (derisk runs on more than
/// LosOS). Blocks until it answers, so it belongs on a thread.
pub fn probe(argv: &[String]) -> Option<String> {
    let (mut child, stdin, events) = spawn(argv).ok()?;
    let answer = match events.recv() {
        Ok(Event::Hello { report }) => report,
        _ => None,
    };
    // Its stdin closing is its cue to exit.
    drop(stdin);
    let _ = child.wait();
    answer
}

/// A report on screen: what happened, and the reporter writing and sending
/// it.
pub struct Reported {
    /// What happened, in a line ([`Problem::summary`]).
    pub summary: String,
    /// The reporter.
    pub reporter: Reporter,
}
