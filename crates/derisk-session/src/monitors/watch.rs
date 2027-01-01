//! Telling Settings that the monitors changed, without it asking again and
//! again: every request has the compositor draw the whole screen.

use std::{
    sync::mpsc,
    time::{Duration, Instant},
};

use serde_json::Value;

use crate::{agent_line, session::Session};

/// A request that waits for the monitors to change.
pub(super) struct Watch {
    /// What the program that asks knows.
    seen: Value,
    reply: mpsc::Sender<String>,
    until: Instant,
}

impl Watch {
    /// How long one waits, so that what a program left behind goes.
    fn patience() -> Duration {
        Duration::from_secs(30)
    }
}

impl Session {
    /// Answers `reply` once the monitors are not as in `seen`.
    pub(crate) fn watch_monitors(&mut self, seen: Value, reply: mpsc::Sender<String>) {
        self.monitors.watches.push(Watch {
            seen,
            reply,
            until: Instant::now() + Watch::patience(),
        });
        self.tell_watches();
    }

    /// Answers the requests that waited long enough.
    pub(super) fn tell_watches(&mut self) {
        if self.monitors.watches.is_empty() {
            return;
        }
        let now = self.monitors_asked(None, None);
        self.monitors.watches.retain(|watch| {
            let waits = watch.seen == now && Instant::now() < watch.until;
            if !waits {
                agent_line::respond(&watch.reply, Ok(now.clone()));
            }
            waits
        });
    }
}
