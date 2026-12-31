//! Locking the screen, and what happens when nobody uses it.

use std::{
    io::Write as _,
    time::{Duration, Instant},
};

use derisk_actions::{
    action::Effect,
    idle::{self, Event as IdleEvent},
    systemd::{self, SessionOp},
};
use derisk_desktop::host::Host;
use tracing::{info, warn};

use super::{idle_watch, session::Session};

impl Session {
    /// Locks the screen now, and tells logind the session is locked.
    pub(super) fn lock_screen(&mut self) {
        // Another locker already hides the session, and unlocking it
        // should not uncover a second lock screen.
        if self.covered() {
            return;
        }
        // A Flatpak has no PAM to ask, so nothing could unlock it again: the
        // desktop around this one locks, and hides it too.
        let host = Host::current();
        if host.is_outside() {
            let lock = ["loginctl", "lock-session"].map(str::to_owned).to_vec();
            if let Err(e) = systemd::run(&host.command(lock)) {
                warn!("asking the computer to lock its screen: {e}");
            }
            return;
        }
        // PAM would be asked about user "" and refuse every password, so the
        // lock could only be left from another VT.
        if self.user.is_empty() {
            warn!(
                "not locking: the session's user name is unknown, so no password could unlock it"
            );
            return;
        }
        self.lock_now();
    }

    pub(super) fn set_locked_hint(&self, locked: bool) {
        if self.execute
            && let Some(path) = &self.logind_path
        {
            let _ = systemd::run(&systemd::locked_hint_argv(path, locked));
        }
    }

    /// Another screen locker took the session, or gave it back. logind is
    /// told, as for derisk's own lock, and derisk does not lock beneath it.
    pub(super) fn session_locked(&mut self, locked: bool) {
        self.locked_elsewhere = locked;
        if locked {
            self.enhanced_assistance_locked();
        }
        self.shell.dimmed = false;
        if !self.lock.is_locked() {
            self.set_locked_hint(locked);
        }
        info!(
            "session {} by another screen locker",
            if locked { "locked" } else { "unlocked" }
        );
    }

    /// (Re)starts swayidle when the session runs for real and the Power
    /// settings it was started for changed, or it exited.
    pub(super) fn sync_idle(&mut self) {
        if !self.execute || self.wayland_display.is_empty() {
            return;
        }
        let power = self.awake.timeouts(self.power, self.covered());
        let changed = self.idle.as_ref().is_some_and(|w| w.power != power);
        let running = self
            .idle
            .as_mut()
            .is_some_and(super::idle_watch::IdleWatch::running);
        let retry = self
            .idle_started
            .is_none_or(|t| t.elapsed() >= Duration::from_mins(1));
        if !changed && (running || !retry) {
            return;
        }
        self.idle_started = Some(Instant::now());
        // The old one goes first, so two never dim the screen at once.
        self.idle = None;
        self.idle = idle_watch::IdleWatch::start(power, &self.wayland_display);
        if !self
            .idle
            .as_mut()
            .is_some_and(super::idle_watch::IdleWatch::running)
        {
            warn!("swayidle did not start: the screen will not dim, lock or suspend when idle");
        }
    }

    /// Acts on what swayidle reported since the last frame.
    pub(super) fn poll_idle(&mut self) {
        // The frame since the lock showed it: the machine may sleep.
        if let Some(watch) = self.idle.as_mut()
            && std::mem::take(&mut watch.sleep_waiting)
        {
            let _ = watch.stdin.write_all(idle::SLEEP_DONE);
        }
        let events = self
            .idle
            .as_ref()
            .map_or_else(Vec::new, |w| w.reported(self.last_tick));
        for event in events {
            match event {
                IdleEvent::Dim => self.shell.dimmed = true,
                IdleEvent::Undim => self.shell.dimmed = false,
                IdleEvent::Lock => {
                    self.lock_screen();
                    // Locked, the screen is the lock screen; dimming it
                    // too would only hide the field.
                    self.shell.dimmed = false;
                }
                IdleEvent::Sleep => {
                    self.lock_screen();
                    self.shell.dimmed = false;
                    if let Some(watch) = self.idle.as_mut() {
                        watch.sleep_waiting = true;
                    }
                }
                // The watch's own (idle_watch.rs).
                IdleEvent::Awake => {}
                IdleEvent::Suspend => self.perform(vec![Effect::Session {
                    op: SessionOp::Suspend,
                }]),
            }
        }
    }
}
