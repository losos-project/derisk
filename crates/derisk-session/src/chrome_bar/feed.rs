//! The bar's state, handed to the GPUI bar the compositor draws.

use std::{
    sync::{Condvar, Mutex, mpsc},
    time::Duration,
};

use derisk_bar::{Bar, MenuEntry, Press, TrayIcon};
use derisk_gpui_shell::bar::Wire;
use mcsapi_compositor::Remote;

use crate::Session;

/// What the session last said the bar shows, and the way back for clicks.
#[derive(Default)]
pub(crate) struct Feed {
    slot: Mutex<Slot>,
    changed: Condvar,
    remote: Mutex<Option<Remote<Session>>>,
}

#[derive(Default)]
struct Slot {
    bar: Bar,
    tray: Vec<TrayIcon>,
    /// Counts changes; the bar has seen those up to `seen`.
    version: u64,
    seen: u64,
}

impl Feed {
    /// How long a menu waits for its app to fill it in, and then shows what
    /// it last had.
    const PATIENCE: Duration = Duration::from_millis(400);

    /// Runs `job` in the session, if that is there.
    fn run(&self, job: impl FnOnce(&mut Session) + Send + 'static) {
        if let Ok(remote) = self.remote.lock()
            && let Some(remote) = remote.as_ref()
        {
            remote.run(job);
        }
    }

    /// Lets clicks reach the session.
    pub(crate) fn connect(&self, remote: Remote<Session>) {
        if let Ok(mut slot) = self.remote.lock() {
            *slot = Some(remote);
        }
    }

    /// The tray generation the bar already holds the icons of.
    pub(crate) fn tray_generation(&self) -> u64 {
        self.slot.lock().map_or(0, |slot| slot.bar.tray_generation)
    }

    /// Replaces what the bar shows, and wakes the bar when that changed
    /// something. A bar whose tray is `None` keeps the icons it had.
    pub(crate) fn store(&self, mut bar: Bar) {
        if let Ok(mut slot) = self.slot.lock() {
            let mut changed = slot.bar != bar;
            if let Some(tray) = bar.tray.take() {
                changed |= slot.tray != tray;
                slot.tray = tray;
            }
            if changed {
                slot.bar = bar;
                slot.version += 1;
                self.changed.notify_all();
            }
        }
    }
}

impl Wire for Feed {
    fn bar(&self, tray: Option<u64>) -> Option<Bar> {
        let slot = self.slot.lock().ok()?;
        let mut bar = slot.bar.clone();
        bar.tray = (tray != Some(bar.tray_generation)).then(|| slot.tray.clone());
        Some(bar)
    }

    fn press(&self, press: &Press) {
        let press = press.clone();
        self.run(move |session| session.bar_pressed(press));
    }

    fn fill(&self, window: u64, title: &str) -> Option<Vec<MenuEntry>> {
        let (ready, filled) = mpsc::channel();
        let opened = title.to_owned();
        self.run(move |session| session.menu_opens(window, opened, ready));
        let _ = filled.recv_timeout(Self::PATIENCE);
        // The session heard of what is in it before this asks.
        let (told, entries) = mpsc::channel();
        let title = title.to_owned();
        self.run(move |session| {
            let _ = told.send(session.menu_entries(window, &title));
        });
        entries.recv_timeout(Self::PATIENCE).ok().flatten()
    }

    /// Wakes when the session stored something new, and every second anyway.
    fn wait(&self) {
        let Ok(mut slot) = self.slot.lock() else {
            return;
        };
        if slot.seen == slot.version {
            slot = match self.changed.wait_timeout(slot, Duration::from_secs(1)) {
                Ok((slot, _)) => slot,
                Err(_) => return,
            };
        }
        slot.seen = slot.version;
    }
}
