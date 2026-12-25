//! When a machine the desktop started for an app is stopped again.

use std::{
    collections::HashSet,
    time::{Duration, Instant},
};

use tracing::info;

use super::{MachineDisplays, orders::Order};

/// How long a machine the desktop started for an app may take to show its
/// first window before it is shut down again: a cold boot under emulation
/// is slow, and an app that never draws one is not worth keeping a machine
/// for.
const BOOT_GRACE: Duration = Duration::from_secs(600);

/// How long a machine the desktop started stays up after its last window
/// closed, in case the person opens another app in it at once.
const IDLE_AFTER: Duration = Duration::from_secs(120);

/// A machine the desktop started for an app, and so stops again when the
/// app is done: nobody else is looking after it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Opened {
    /// When an app was last opened in it.
    pub(super) since: Instant,
    /// Whether any window of it has been seen since.
    seen: bool,
    /// When a window of it was last seen.
    pub(super) last: Instant,
}

/// What [`Opened::verdict`] says to do with a machine.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Verdict {
    /// Leave it up (or still starting).
    Keep,
    /// Nothing is using it: shut it down.
    ShutDown,
    /// It stopped by itself or never started: stop looking after it.
    Forget,
}

impl Opened {
    pub(super) fn new(now: Instant) -> Self {
        Self {
            since: now,
            seen: false,
            last: now,
        }
    }

    /// What to do with the machine now: `running` is whether libvirt says
    /// it runs, `windows` whether one of its windows is open.
    pub(super) fn verdict(&mut self, now: Instant, running: bool, windows: bool) -> Verdict {
        if !running {
            // Not up yet while the app waits for it to boot, or gone.
            return if now.duration_since(self.since) < BOOT_GRACE {
                Verdict::Keep
            } else {
                Verdict::Forget
            };
        }
        if windows {
            self.seen = true;
            self.last = now;
            return Verdict::Keep;
        }
        let waited = now.duration_since(if self.seen { self.last } else { self.since });
        let limit = if self.seen { IDLE_AFTER } else { BOOT_GRACE };
        if waited >= limit {
            Verdict::ShutDown
        } else {
            Verdict::Keep
        }
    }
}

impl MachineDisplays {
    /// Remembers that an app was opened in `machine`, which makes it this
    /// session's to stop when the app's windows are gone.
    pub(super) fn note_opened(&mut self, machine: &str, app: &str) {
        let apps = self.apps.get(machine).into_iter().flatten();
        let name = apps.clone().find(|a| a.id == app).map_or(app, |a| &a.name);
        self.openings.ask(machine, app, name);
        let now = Instant::now();
        self.opened
            .entry(machine.to_owned())
            .and_modify(|o| {
                o.since = now;
                o.last = now;
            })
            .or_insert_with(|| Opened::new(now));
    }

    /// Shuts down the machines this session started for apps once none of
    /// their windows is left (`windows` names the machines that have one),
    /// so a person who never sees the machines never has to stop them.
    /// A machine started any other way is left alone.
    pub fn tidy(&mut self, windows: &HashSet<String>) {
        let now = Instant::now();
        let running: HashSet<&str> = self
            .machines
            .iter()
            .filter(|m| m.state.is_active())
            .map(|m| m.name.as_str())
            .collect();
        let mut stop = Vec::new();
        self.opened.retain(|name, opened| {
            match opened.verdict(now, running.contains(name.as_str()), windows.contains(name)) {
                Verdict::Keep => true,
                Verdict::ShutDown => {
                    stop.push(name.clone());
                    false
                }
                Verdict::Forget => false,
            }
        });
        for name in stop {
            info!(machine = name, "no window left; shutting the machine down");
            self.send(Order::ShutDown(name));
        }
    }

    /// Forgets the machines this session was to stop, for a person who
    /// manages them themselves.
    pub fn keep_all(&mut self) {
        self.opened.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_machine_is_kept_while_it_boots_and_while_a_window_is_open() {
        let start = Instant::now();
        let mut o = Opened::new(start);
        let at = |secs| start + Duration::from_secs(secs);
        // Booting: not running yet.
        assert_eq!(o.verdict(at(30), false, false), Verdict::Keep);
        // Up, its first window not drawn yet.
        assert_eq!(o.verdict(at(60), true, false), Verdict::Keep);
        assert_eq!(o.verdict(at(90), true, true), Verdict::Keep);
        // The window closes; a short while later nothing has changed.
        assert_eq!(o.verdict(at(150), true, false), Verdict::Keep);
        // Two minutes after the last window it is shut down.
        assert_eq!(o.verdict(at(90 + 121), true, false), Verdict::ShutDown);
    }

    #[test]
    fn a_machine_that_never_draws_is_shut_down_and_one_that_never_started_is_forgotten() {
        let start = Instant::now();
        let at = |secs| start + Duration::from_secs(secs);
        let mut up = Opened::new(start);
        assert_eq!(up.verdict(at(599), true, false), Verdict::Keep);
        assert_eq!(up.verdict(at(600), true, false), Verdict::ShutDown);
        let mut down = Opened::new(start);
        assert_eq!(down.verdict(at(599), false, false), Verdict::Keep);
        assert_eq!(down.verdict(at(600), false, false), Verdict::Forget);
    }
}
