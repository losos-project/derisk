//! Windows that stopped responding, and reports of problems.

use std::{
    process::Command as ProcessCommand,
    time::{Duration, Instant},
};

use derisk_actions::report::{self, Problem, Reported, Reporter};
use mcsapi::WindowId;
use tracing::{info, warn};

use super::session::Session;

/// A window that stopped responding.
pub(super) struct Hung {
    pub(super) window: WindowId,
    /// When it went silent: the compositor tells only once it has been for
    /// [`UNRESPONSIVE_AFTER`].
    pub(super) since: Instant,
    /// Whether the person chose to wait for it, or reported it: its card
    /// stays away until it answers and stops again.
    pub(super) waiting: bool,
}

/// How long mcsapi's compositor waits for a pong before it says a window
/// stopped responding.
const UNRESPONSIVE_AFTER: Duration = Duration::from_secs(5);

impl Session {
    pub(super) fn window_responding(&mut self, window: WindowId, responding: bool) {
        if responding {
            self.hung.retain(|h| h.window != window);
        } else if !self.hung.iter().any(|h| h.window == window) {
            let now = Instant::now();
            self.hung.push(Hung {
                window,
                since: now.checked_sub(UNRESPONSIVE_AFTER).unwrap_or(now),
                waiting: false,
            });
        }
    }

    /// Shows the report of `problem`, written by the reporter. For a window
    /// that stopped responding, `window` is where its process and how long
    /// it has been silent come from.
    pub(super) fn open_report(&mut self, mut problem: Problem, window: Option<WindowId>) {
        if !self.shell.can_report {
            info!(?problem, "this system sends no reports");
            return;
        }
        if let (Problem::NotResponding { pid, seconds, .. }, Some(window)) = (&mut problem, window)
        {
            *pid = self.pids.get(&window).copied();
            *seconds = self
                .hung
                .iter()
                .find(|h| h.window == window)
                .map_or(0, |h| h.since.elapsed().as_secs());
        }
        let name = match &problem {
            Problem::NotResponding { app, .. } | Problem::Stuck { app, .. } => {
                self.shell.apps.look(app).name.into_owned()
            }
            Problem::Failed { .. } => String::new(),
        };
        match Reporter::start(&report::command(), &problem) {
            Ok(reporter) => {
                self.report = Some(Reported {
                    summary: problem.summary(&name),
                    reporter,
                });
            }
            Err(e) => warn!(error = %e, "cannot start {}", report::PROGRAM),
        }
    }
}

/// Ends a window's process that stopped responding, with SIGKILL: it is
/// not running its event loop, so it would not act on a gentler signal
/// either. Through kill(1), which keeps unsafe code to `pam`.
pub(super) fn force_quit(pid: u32) {
    let pid = pid.to_string();
    match ProcessCommand::new("kill")
        .args(["-s", "KILL", "--", &pid])
        .status()
    {
        Ok(status) if status.success() => info!(pid, "force quit"),
        Ok(status) => warn!(pid, %status, "kill refused"),
        Err(e) => warn!(pid, error = %e, "cannot run kill"),
    }
}
