//! Saying so when the computer does not restart, shut down or sleep, or
//! the person is not logged out, after they asked for it.

use derisk_words::t;
use std::{io, process::Output, time::Instant};

use derisk_actions::systemd::SessionOp;
use derisk_branding::Branding;
use derisk_shell::notification_stack::Incoming;

use super::Session;

/// A session operation that was not carried out.
struct Refused;

impl Refused {
    /// The notification that says `op` failed and why, from the command
    /// that ran it; `None` when it worked. The screen locks whatever
    /// logind answers, so locking has nothing to say.
    fn card(op: SessionOp, ran: io::Result<Output>) -> Option<Incoming> {
        let summary = match op {
            SessionOp::Lock | SessionOp::SwitchUser => return None,
            SessionOp::Suspend => t!("Could not suspend"),
            SessionOp::Hibernate => t!("Could not hibernate"),
            SessionOp::Logout => t!("Could not log out"),
            SessionOp::Reboot => t!("Could not restart"),
            SessionOp::PowerOff => t!("Could not shut down"),
        };
        let why = match ran {
            Ok(out) if out.status.success() => return None,
            Ok(out) => Self::reason(&String::from_utf8_lossy(&out.stderr)),
            Err(error) => error.to_string(),
        };
        Some(Incoming {
            app_name: Branding::system().name().into(),
            summary: summary.into(),
            body: why,
            expire_timeout: -1,
            ..Incoming::default()
        })
    }

    /// Why, from what systemctl or loginctl said, such as "Call to Reboot
    /// failed: Operation denied due to active block inhibitor".
    fn reason(stderr: &str) -> String {
        let line = stderr
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .unwrap_or(t!("The system did not say why."));
        if line.contains("block inhibitor") {
            return t!(
                "Something is running that must not be interrupted, such as a firmware \
                    update. Try again once it is done."
            )
            .into();
        }
        let why = line.split_once(": ").map_or(line, |(_, why)| why);
        why.to_owned()
    }
}

impl Session {
    /// Tells the person when `op`, which `ran`, was refused, and opens the
    /// screen again if it had shut for it.
    pub(super) fn tell_refused(&mut self, op: SessionOp, ran: io::Result<Output>) {
        if let Some(card) = Refused::card(op, ran) {
            self.notifications.notify(card, Instant::now());
            self.ui.open_up();
            self.ended = None;
            self.redraw = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use derisk_actions::systemd;

    use super::*;

    /// The notification after `script` ran for `op`: its two lines.
    fn told(op: SessionOp, script: &str) -> Option<(String, String)> {
        let argv = ["sh", "-c", script].map(str::to_owned);
        Refused::card(op, systemd::run(&argv)).map(|card| (card.summary, card.body))
    }

    #[test]
    fn a_refusal_says_what_did_not_happen_and_why() {
        let inhibited = "echo 'Call to Reboot failed: Operation denied due to active \
                         block inhibitor' >&2; exit 1";
        let (summary, body) = told(SessionOp::Reboot, inhibited).unwrap();
        assert_eq!(summary, "Could not restart");
        assert!(body.starts_with("Something is running that must not be interrupted"));

        let denied = "echo 'Call to Suspend failed: Access denied' >&2; echo more >&2; exit 1";
        assert_eq!(
            told(SessionOp::Suspend, denied),
            Some(("Could not suspend".into(), "Access denied".into()))
        );
        let silent = told(SessionOp::Logout, "exit 1").unwrap();
        assert_eq!(silent.1, "The system did not say why.");
        let missing = systemd::run(&["/no/such/program".to_owned()]);
        assert!(Refused::card(SessionOp::PowerOff, missing).is_some());
    }

    #[test]
    fn nothing_is_said_when_it_worked_or_the_screen_locked_anyway() {
        assert_eq!(told(SessionOp::Reboot, "echo note >&2"), None);
        assert_eq!(told(SessionOp::Lock, "exit 1"), None);
        assert_eq!(told(SessionOp::SwitchUser, "exit 1"), None);
    }
}
