//! Carrying out what the person asked a system for.

use derisk_words::t;
use std::{
    io::{Error, ErrorKind},
    process::{Command, Stdio},
};

use super::{Asker, Order};
use crate::{Act, Guest};

impl Asker {
    pub(super) fn obey(&self, order: &Order) -> Result<String, String> {
        let done = match (order, self.guest) {
            // The setup is the person's user unit, which carries on with the
            // app closed: the download alone takes minutes.
            (Order::Act(Act::SetUp), Guest::Android) => Self::ran(
                "systemctl",
                &[
                    "--user",
                    "--no-block",
                    "start",
                    "android-app-support-setup.service",
                ],
            ),
            (Order::Act(Act::SetUp), _) => Self::ran(self.guest.command(), &["setup"]),
            (Order::Answer(id), _) => Self::ran(self.guest.command(), &["answer", id]),
            (Order::Act(Act::Start), _) => Self::ran(self.guest.command(), &["start"]),
            (Order::Act(Act::Stop), _) => Self::ran(self.guest.command(), &["stop"]),
            (Order::Act(Act::Choose), _) => Self::ran(self.guest.command(), &["choose"]),
            // The phone's window, and an app's, run until they close:
            // started, not waited for.
            (Order::Act(Act::Screen), Guest::Android) => self.spawn(&["phone"]),
            (Order::Act(Act::Screen), _) => self.spawn(&["screen"]),
            (Order::Open(id), Guest::Android) => self.spawn(&["run", id]),
            (Order::Open(id), _) => self.spawn(&["open", id]),
            (Order::Show(_), _) => Ok(()),
        };
        done.map(|()| match order {
            Order::Act(act) => act.done(self.guest),
            Order::Answer(_) => String::new(),
            Order::Open(_) | Order::Show(_) => t!("Opening the app").to_owned(),
        })
    }

    /// Runs `program` to its end; its last line of errors is what a failure
    /// says.
    pub(super) fn ran(program: &str, args: &[&str]) -> Result<(), String> {
        let output = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .output()
            .map_err(|error| Self::not_run(program, &error))?;
        if output.status.success() {
            return Ok(());
        }
        let errors = String::from_utf8_lossy(&output.stderr);
        let last = errors.lines().last().unwrap_or(t!("it failed"));
        let own = format!("{program}: ");
        Err(last.strip_prefix(&own).unwrap_or(last).to_owned())
    }

    /// Why `program` itself did not start, which a person cannot tell from
    /// the kernel's "No such file or directory".
    fn not_run(program: &str, error: &Error) -> String {
        if error.kind() == ErrorKind::NotFound {
            t!(
                "The program %{program} is missing, and this needs it.",
                program
            )
        } else {
            t!("%{program} could not be started: %{error}", program, error)
        }
    }

    /// Starts the system's program and leaves it running, as a transient
    /// user unit in the apps' slice, the way derisk launches any app: the
    /// window outlives this app, and nothing here has a child to reap.
    fn spawn(&self, args: &[&str]) -> Result<(), String> {
        let mut unit = vec![
            "--user",
            "--no-block",
            "--collect",
            "--quiet",
            "--slice=app.slice",
            "--property=Type=exec",
            "--",
            self.guest.command(),
        ];
        unit.extend_from_slice(args);
        Self::ran("systemd-run", &unit)
    }
}
