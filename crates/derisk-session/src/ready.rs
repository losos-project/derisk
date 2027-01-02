//! Opening apps before they are asked for ([`derisk_services::ready`]).

use std::{path::Path, time::Instant};

use derisk_actions::systemd;
use derisk_services::ready::{Freezer, Launcher, Memory, Ready, Used};
use mcsapi::WindowId;
use mcsapi_compositor::Command;
use tracing::{debug, info, warn};

use super::Session;

mod units;

/// How many apps wait at most.
enum Most {
    /// About what a person has in turns. Each holds 100 to 200 megabytes.
    Whole = 8,
    /// With the memory of the others compressed.
    Squeezed = 16,
}

/// The apps that wait, and the ones opened last, which are to.
pub(super) struct ReadyApps {
    pub(super) list: Ready,
    used: Used,
    /// The process of the app that is being shown.
    showing: Option<u32>,
}

impl ReadyApps {
    pub(super) fn new() -> Self {
        Self {
            list: Ready::new(Instant::now()),
            used: Used::open(),
            showing: None,
        }
    }
}

impl Session {
    /// Shows `app` if it was opened ahead of time. What of it changed since
    /// has the launcher start it again, and end the one that waits.
    pub(super) fn show_ready(&mut self, app: &str) -> bool {
        let Some(launcher) = self.launcher(app) else {
            return false;
        };
        let now = Instant::now();
        self.ready.list.disturbed(app, now);
        if self.privacy.remember_recent
            && let Err(e) = self.ready.used.note(app)
        {
            warn!(app, "cannot remember that it was opened: {e}");
        }
        let Some(waiting) = self.ready.list.take(app) else {
            return false;
        };
        if launcher.changed_since(waiting.opened()) {
            return false;
        }
        let Some(process) = waiting.process else {
            // It is on its way, and further than another would be. Its
            // window comes like any other's now.
            launcher.shown_soon();
            return true;
        };
        if let Err(e) = Self::let_go(process) {
            warn!(app, "cannot let it go on: {e}");
            return false;
        }
        if let Err(e) = launcher.shown() {
            warn!(app, "its network stays held: {e}");
        }
        self.commands.push(Command::ShowWaiting(process));
        self.ready.showing = Some(process);
        self.redraw = true;
        true
    }

    pub(super) fn let_go(process: u32) -> std::io::Result<()> {
        Freezer::of(process).map_or(Ok(()), |freezer| freezer.thaw())
    }

    fn launcher(&mut self, app: &str) -> Option<Launcher> {
        Launcher::parse(&self.installed_entry(app)?.argv())
    }

    /// Whether a new window of `process` waits, and its size.
    pub(super) fn ready_waits(&mut self, process: u32) -> Option<(i32, i32)> {
        if self.ready.list.is_empty() {
            return None;
        }
        let unit = systemd::unit_of_pid(process);
        if !self.ready.list.claims(process, unit.as_deref()) {
            return None;
        }
        self.shell.size_of_next()
    }

    /// A window of an app that was ready is there at once. Growing in would
    /// take longer than all the rest.
    pub(super) fn ready_shown(&mut self, window: WindowId, process: u32) {
        if self.ready.showing == Some(process) {
            self.window_motion.there(window);
        }
    }

    /// A window went. Once its app has ended, that may be readied again.
    pub(super) fn ready_closed(&mut self, window: WindowId) {
        if let Some((app, _)) = self.shell.window_label(window) {
            let app = format!("{app}.desktop");
            self.ready.list.disturbed(&app, Instant::now());
        }
    }

    /// Every second: readies the next app, freezes one that has drawn, and
    /// ends what is not wanted or has no room.
    pub(super) fn tick_ready(&mut self) {
        let now = Instant::now();
        self.ready.showing = None;
        for lost in self.ready.list.lost(now, |process| {
            Path::new("/proc").join(process.to_string()).exists()
        }) {
            debug!(app = lost.app, "ended before it was opened");
            Self::end(lost);
        }
        for process in self.ready.list.finished(now) {
            match Freezer::of(process).map(|freezer| freezer.freeze()) {
                Some(Ok(())) => debug!(process, "an app waits"),
                Some(Err(e)) => warn!(process, "cannot freeze an app that waits: {e}"),
                None => {}
            }
        }
        if !self.privacy.remember_recent {
            self.ready.used.forget();
        }
        let memory = Memory::now();
        let wanted = self.ready_wanted();
        let mut most = self.ready.list.sort(&wanted);
        if memory.is_short() {
            most = most.min(self.ready.list.len().saturating_sub(1));
        }
        for waiting in self.ready.list.beyond(most) {
            info!(app = waiting.app, "no longer kept ready");
            Self::end(waiting);
        }
        let squeezed = self.ready.list.squeeze(Most::Whole as usize);
        if let Some(freezer) = squeezed.and_then(Freezer::of) {
            freezer.squeeze();
        }
        let may = !self.lock.is_locked() && !self.background.is_paused();
        if may && memory.has_room() {
            self.ready_next(&wanted, now);
        }
    }

    fn keeps_ready(&self) -> bool {
        let wanted = self.settings.current().desktop.ready_apps && self.privacy.remember_recent;
        wanted && self.execute && self.ending.is_empty() && !self.shell.look().low_power
    }
}

#[cfg(test)]
mod tests;
