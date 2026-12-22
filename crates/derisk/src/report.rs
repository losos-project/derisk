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
//! [`Report`] is the page both draw: the whole text, exactly as it would be
//! sent, a field for the person's own note, and then the sign-in code with
//! a QR code for a phone, and the issue's address once it is filed. Nothing
//! is sent until the person says so.

use std::{
    io::{self, BufRead, BufReader, Write},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
};

use egui::{RichText, Ui};
use mcsapi::toolkit::egui;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tracing::warn;

mod page;

pub use page::ShowReport;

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
    /// The report it is writing.
    pub report: Report,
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
            report: Report::default(),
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
            self.report.state = Reporting::Failed(format!("The reporter stopped: {e}"));
        }
    }

    /// Takes in what the reporter said since the last call.
    pub fn poll(&mut self) {
        while let Ok(event) = self.events.try_recv() {
            self.report.apply(event);
        }
    }

    /// Sends the report, the person's note first.
    pub fn send(&mut self) {
        self.report.state = Reporting::Starting;
        let line = send_line(&self.report.note);
        self.write(&line);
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

/// The dialog a report is shown in over the desktop: what happened, the
/// report, and Cancel and Send (Done once it is sent).
pub struct ReportDialog {
    /// What happened, in a line ([`Problem::summary`]).
    pub summary: String,
    /// The reporter writing and sending it.
    pub reporter: Reporter,
}

impl ReportDialog {
    /// Draws it, `width` wide at most. Returns whether it stays open.
    pub fn show(&mut self, ui: &mut Ui, width: f32) -> bool {
        use mcsapi_components::NativeDialog;
        use mcsapi_ui::dialog::{ActionRole, DialogAction};

        self.reporter.poll();
        let report = &self.reporter.report;
        // The reporter answers between frames: from a thread, which egui
        // does not hear.
        if !report.sent() && !matches!(report.state, Reporting::Ready) {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(200));
        }
        let actions: Vec<DialogAction> = if report.sent() {
            vec![DialogAction::new("Done", ActionRole::Default)]
        } else if report.can_send() {
            vec![
                DialogAction::new("Cancel", ActionRole::Cancel),
                DialogAction::new("Send", ActionRole::Default),
            ]
        } else {
            vec![DialogAction::new("Cancel", ActionRole::Cancel)]
        };
        let mut open = true;
        let summary = self.summary.clone();
        let reporter = &mut self.reporter;
        let answer = NativeDialog::new("derisk-report", &mut open, "Report a problem")
            .width(width)
            .show(ui.ctx(), |ui| {
                ui.label(RichText::new(&summary).size(18.0).strong());
                ui.add_space(10.0);
                ui.allocate_ui(egui::vec2(ui.available_width(), 380.0), |ui| {
                    reporter.report.show(ui);
                });
                ui.add_space(12.0);
                NativeDialog::actions(ui, &actions)
            })
            .flatten();
        let chosen = answer.map(|i| actions[i].role);
        match chosen {
            Some(ActionRole::Default) if self.reporter.report.sent() => false,
            Some(ActionRole::Default) => {
                self.reporter.send();
                true
            }
            Some(_) => {
                self.reporter.cancel();
                false
            }
            None if !open => {
                self.reporter.cancel();
                false
            }
            None => true,
        }
    }
}
