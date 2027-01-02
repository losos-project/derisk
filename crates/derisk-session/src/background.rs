//! What the session does by itself now and then, and the pause of it while a
//! window fills the screen.

use std::{
    sync::mpsc::{self, Sender},
    thread,
    time::{Duration, Instant},
};

use derisk_actions::systemd::{self, FullscreenTarget};
use tracing::{info, warn};

use super::session::Session;

/// When each of these was done last, and whether they wait.
#[derive(Debug, Default)]
pub(super) struct Background {
    sleep_check: Option<Instant>,
    sweep: Option<Instant>,
    /// Since when a window has filled the screen.
    filled: Option<Instant>,
    paused: bool,
    /// The thread that tells systemd, so that no frame waits for it.
    told: Option<Sender<bool>>,
}

impl Background {
    /// How long a window fills the screen before anything is paused, so that
    /// a look at a picture stops nothing.
    fn patience() -> Duration {
        Duration::from_secs(3)
    }

    /// Whether what can wait does.
    pub(super) fn is_paused(&self) -> bool {
        self.paused
    }

    /// Takes in whether a window fills the screen. Returns what to tell the
    /// system when that changes whether anything waits.
    fn watch(&mut self, filled: bool, now: Instant) -> Option<bool> {
        if filled {
            self.filled.get_or_insert(now);
        } else {
            self.filled = None;
        }
        let paused = self
            .filled
            .is_some_and(|since| now.duration_since(since) >= Self::patience());
        let changed = paused != self.paused;
        self.paused = paused;
        changed.then_some(paused)
    }

    /// Whether to ask now if the machine can hibernate.
    pub(super) fn sleep_check_due(&mut self, now: Instant) -> bool {
        Self::due(&mut self.sleep_check, now, Duration::from_secs(30))
    }

    /// Whether to apply the privacy settings to files now.
    pub(super) fn sweep_due(&mut self, now: Instant) -> bool {
        Self::due(&mut self.sweep, now, Duration::from_mins(5))
    }

    /// Has the next second apply the privacy settings to files.
    pub(super) fn sweep_soon(&mut self) {
        self.sweep = None;
    }

    fn due(last: &mut Option<Instant>, now: Instant, every: Duration) -> bool {
        let due = last.is_none_or(|last| now.duration_since(last) >= every);
        if due {
            *last = Some(now);
        }
        due
    }

    /// Has the system pause its background work, or go on with it.
    fn tell(&mut self, paused: bool) {
        let told = self.told.get_or_insert_with(Self::teller);
        if told.send(paused).is_err() {
            warn!("the thread that pauses background work has ended");
            self.told = None;
        }
    }

    fn teller() -> Sender<bool> {
        let (told, asked) = mpsc::channel();
        thread::spawn(move || {
            while let Ok(first) = asked.recv() {
                // Only the last counts when several came meanwhile.
                let paused = asked.try_iter().last().unwrap_or(first);
                match systemd::run(&FullscreenTarget::argv(paused)) {
                    Ok(ran) if ran.status.success() => {}
                    Ok(ran) => warn!(
                        paused,
                        "cannot tell systemd of a fullscreen window: {}",
                        String::from_utf8_lossy(&ran.stderr).trim()
                    ),
                    Err(e) => warn!(paused, "cannot run systemctl: {e}"),
                }
            }
        });
        told
    }
}

impl Session {
    /// Every frame: pauses what can wait soon after a window has a monitor
    /// to itself, and goes on with it at once when the person leaves the
    /// window, locks the screen or searches.
    pub(super) fn pause_background(&mut self) {
        let searches = self.shell.overview_visible() || self.shell.palette_visible();
        let locked = self.lock.is_locked() || self.locked_elsewhere;
        let filled = self.shell.is_fullscreen() && !searches && !locked;
        let Some(paused) = self.background.watch(filled, Instant::now()) else {
            return;
        };
        info!(paused, "background work");
        if self.execute {
            self.background.tell(paused);
        }
    }
}

#[cfg(test)]
mod tests;
