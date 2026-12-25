//! What the session looks at every frame, and once a second.

use std::{
    path::Path,
    time::{Duration, Instant},
};

use derisk_actions::{action::Action, privacy, systemd};
use derisk_ipc::model;
use derisk_shell::{effects::Effects, overview::Battery};
use derisk_time::Clock;
use tracing::{debug, info, warn};

use super::{agent_socket::SHELL, apps::palette_apps, session::Session};
use derisk_services::box_search;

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
        if !self.tutorial_checked && self.startup_done() && !self.lock.is_locked() {
            self.tutorial_checked = true;
            if self.tutorial_mark.as_ref().is_some_and(|m| !m.exists()) {
                self.dispatch(vec![Action::Tutorial {
                    visible: Some(true),
                }]);
                self.redraw = true;
            }
        }
        // Every frame, so a banner goes when its time is up rather than
        // up to a second later.
        self.notifications.expire(Instant::now());
        self.poll_pictures();
        // Every frame, so what the index finds shows the frame after it
        // answers.
        if let Some(search) = &mut self.file_search
            && let Some(found) = search.poll(self.ui.palette.file_search())
        {
            self.ui.palette.set_file_matches(found);
            self.redraw = true;
        }
        // The same for the boxes, whose rows come from the `boxes` source.
        // The shell holds it from the start, with no rows until a search
        // finds some, so no agent connection can register rows under it.
        if !self.shell.palette_sources.has(box_search::SOURCE) {
            let _ = self.shell.palette_sources.register(
                box_search::SOURCE.into(),
                box_search::palette("", Vec::new()),
                Some(SHELL),
            );
        }
        if let Some(search) = &mut self.box_search
            && let Some((text, hits)) = search.poll(self.ui.palette.box_search())
        {
            if let Err(e) = self.shell.palette_sources.register(
                box_search::SOURCE.into(),
                box_search::palette(&text, hits),
                Some(SHELL),
            ) {
                debug!(error = e, "the boxes' rows are not in the palette");
            }
            self.redraw = true;
        }
        // Every frame, before the host asks where the windows are.
        self.move_windows();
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
        if self
            .last_tick
            .is_some_and(|t| t.elapsed() < Duration::from_secs(1))
        {
            return;
        }
        self.last_tick = Some(Instant::now());
        // Only a real session counts, so trying derisk out nested in
        // another desktop doesn't quicken the person's own.
        let in_use = self.execute && !self.lock.is_locked() && !self.shell.dimmed;
        self.familiarity.tick(Instant::now(), in_use);
        self.tick_machines();
        self.tick_ready();
        self.shell.clock = Clock::now_local();
        self.shell.battery = Battery::read(Path::new("/sys/class/power_supply"));
        if let Some(settings) = self.settings.poll() {
            self.redraw = true;
            self.shell.effects = Effects::from_settings(&settings);
            self.shell.set_gaps(settings.desktop.gaps);
            self.shortcuts = settings.shortcuts;
            self.ui.palette.apps =
                palette_apps(&self.core_apps, &self.installed, settings.machines.show);
            self.power = settings.power;
            self.wallpaper.configure(&settings.wallpaper);
            self.skydive_configure(&settings.skydive);
            let assistant = &settings.assistant;
            self.model = assistant.use_model.then(|| model::Config {
                url: assistant.url.clone(),
                model: assistant.model.clone(),
            });
            self.shell.model = self.model.as_ref().map(|c| c.model.clone());
            if settings.privacy != self.privacy {
                self.privacy = settings.privacy;
                self.last_sweep = None;
            }
            self.apply_theme();
        }
        if !self.privacy.remember_recent {
            self.ui.palette.history = Default::default();
        }
        self.sweep();
        self.sync_idle();
        if let Ok(to) = self.reports_to.try_recv() {
            if let Some(to) = &to {
                info!(to, "problems can be reported");
            }
            self.shell.can_report = to.is_some();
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
                self.shell.can_hibernate = systemd::can_hibernate();
            }
        }
        // Learned words reach the disk at most twice a minute.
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
            .is_some_and(|t| t.elapsed() < Duration::from_secs(300))
        {
            return;
        }
        self.last_sweep = Some(Instant::now());
        let Some(data) = privacy::data_home() else {
            return;
        };
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64);
        match privacy::sweep(&self.privacy, &data, now) {
            Ok(swept) if swept.trashed > 0 => {
                info!("emptied {} old item(s) from the trash", swept.trashed)
            }
            Ok(_) => {}
            Err(e) => warn!("privacy sweep: {e}"),
        }
    }
}
