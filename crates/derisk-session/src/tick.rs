//! What the session looks at every frame, and once a second.

use std::{
    path::Path,
    time::{Duration, Instant},
};

use derisk_actions::{privacy, systemd};
use derisk_shell::overview::Battery;
use derisk_time::Clock;
use tracing::{info, warn};

use super::{notch::Notch, session::Session};

impl Session {
    /// Refreshes the clock, battery, effect settings and failed units about
    /// once a second, and whether the machine can hibernate every half
    /// minute.
    pub(super) fn tick(&mut self) {
        self.motion_clock.set_speed(self.motion_speed());
        self.ui.motion_speed = self.motion_speed();
        self.motion_ms = self
            .motion_clock
            .at(self.start.elapsed().as_secs_f64() * 1000.0);
        self.poll_idle();
        self.retry_lock();
        self.tell_locked();
        self.dim_for_password();
        self.offer_tour();
        // Every frame, so a banner goes when its time is up rather than
        // up to a second later.
        self.notifications.expire(Instant::now());
        self.tick_osd();
        self.poll_pictures();
        self.list_notifications();
        self.poll_searches();
        // Every frame, before the host asks where the windows are.
        self.move_windows();
        self.finish_ending();
        if self
            .last_tick
            .is_some_and(|t| t.elapsed() < Duration::from_secs(1))
        {
            return;
        }
        self.last_tick = Some(Instant::now());
        self.tick_second();
    }

    /// Refreshes what changes slower than a frame.
    fn tick_second(&mut self) {
        // Only a real session counts, so trying derisk out nested in
        // another desktop doesn't quicken the person's own.
        let in_use = self.execute && !self.lock.is_locked() && !self.shell.dimmed;
        self.familiarity.tick(Instant::now(), in_use);
        self.tick_machines();
        self.tick_ready();
        self.shell.clock = Clock::now_local();
        self.shell.battery = Battery::read(Path::new("/sys/class/power_supply"));
        let notched = self.monitors.main_is_built_in();
        let notch = if notched { Notch::share() } else { 0.0 };
        self.shell.set_notch(notch);
        self.take_settings();
        self.take_keyboard();
        self.take_touchscreens();
        self.arrange_monitors();
        self.sweep();
        self.sync_idle();
        if let Ok(to) = self.reports_to.try_recv() {
            if let Some(to) = &to {
                info!(to, "problems can be reported");
            }
            self.shell.can.report = to.is_some();
        }
        if self.execute {
            self.shell.failed_units = systemd::failed_units();
            // logind works the answer out from swap and memory, which is
            // more than a frame should wait on every second.
            if self
                .last_sleep_check
                .is_none_or(|t| t.elapsed() >= Duration::from_secs(30))
            {
                self.last_sleep_check = Some(Instant::now());
                self.shell.can.hibernate = systemd::can_hibernate();
            }
        }
        self.save_words();
    }

    /// Ends the session once the screen has shut, and opens the screen again
    /// when the session is still here a while later.
    fn finish_ending(&mut self) {
        if !self.ending.is_empty() && self.ui.has_shut() {
            let ending = std::mem::take(&mut self.ending);
            // Before it runs, as a refusal opens the screen again itself.
            self.ended = Some(Instant::now());
            self.perform(ending);
            self.redraw = true;
        }
        // Still here a while later (not --execute, say): the screen opens
        // again.
        if self
            .ended
            .is_some_and(|t| t.elapsed() >= Duration::from_secs(5))
        {
            self.ended = None;
            self.ui.open_up();
            self.redraw = true;
        }
    }

    /// Writes learned words to the disk, at most twice a minute.
    fn save_words(&mut self) {
        if self.osk.words().is_dirty()
            && self.words_saved.elapsed() >= Duration::from_secs(30)
            && let Some(path) = &self.words
        {
            self.words_saved = Instant::now();
            if let Err(e) = self.osk.words().save(path) {
                warn!("{}: {e}", path.display());
            }
        }
    }

    /// Applies Settings → Privacy to files on disk: right after it changes
    /// and then every few minutes, so a recent-files list an app writes
    /// again goes away soon after.
    fn sweep(&mut self) {
        if self
            .last_sweep
            .is_some_and(|t| t.elapsed() < Duration::from_mins(5))
        {
            return;
        }
        self.last_sweep = Some(Instant::now());
        let Some(data) = privacy::data_home() else {
            return;
        };
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs().cast_signed());
        match privacy::sweep(&self.privacy, &data, now) {
            Ok(swept) if swept.trashed > 0 => {
                info!("emptied {} old item(s) from the trash", swept.trashed);
            }
            Ok(_) => {}
            Err(e) => warn!("privacy sweep: {e}"),
        }
    }
}
