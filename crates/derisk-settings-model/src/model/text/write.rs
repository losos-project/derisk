//! Writing every setting out again.

use crate::model::Settings;

impl Settings {
    /// Serializes every setting, one `key = value` per line.
    pub fn to_text(&self) -> String {
        let (a, d, i, n, p) = (
            &self.appearance,
            &self.desktop,
            &self.input,
            &self.notifications,
            &self.power,
        );
        let (b, win, w) = (&self.top_bar, &self.windows, &self.wallpaper);
        format!(
            "# derisk settings, written by the Settings app.\n\
             appearance.theme = {}\n\
             appearance.scheme = {}\n\
             appearance.accent = {}\n\
             appearance.text_scale = {}\n\
             appearance.reduce_motion = {}\n\
             appearance.settle_motion = {}\n\
             appearance.blur = {}\n\
             appearance.top_bar_opacity = {}\n\
             appearance.overview_opacity = {}\n\
             appearance.snap_assist_opacity = {}\n\
             desktop.layout = {}\n\
             desktop.gaps = {}\n\
             desktop.workspaces = {}\n\
             desktop.profile = {}\n\
             desktop.vrr = {}\n\
             desktop.ready_apps = {}\n\
             input.natural_scroll = {}\n\
             input.tap_to_click = {}\n\
             input.repeat_delay_ms = {}\n\
             input.repeat_rate = {}\n\
             notifications.do_not_disturb = {}\n\
             notifications.sounds = {}\n\
             notifications.lock_screen_previews = {}\n\
             power.dim_after_min = {}\n\
             power.lock_after_min = {}\n\
             power.suspend_after_min = {}\n\
             power.low_power = {}\n\
             power.gpu_rendering = {}\n\
             top_bar.position = {}\n\
             top_bar.autohide = {}\n\
             top_bar.search = {}\n\
             top_bar.app_name = {}\n\
             top_bar.date = {}\n\
             top_bar.battery = {}\n\
             top_bar.clock_24h = {}\n\
             windows.corner_radius = {}\n\
             windows.shadows = {}\n\
             wallpaper.kind = {}\n\
             wallpaper.path = {}\n\
             wallpaper.url = {}\n\
             wallpaper.fit = {}\n\
             wallpaper.color = {}\n\
             wallpaper.color2 = {}\n\
             wallpaper.interval_min = {}\n\
             wallpaper.shuffle = {}\n\
             wallpaper.pause_when_covered = {}\n\
             wallpaper.pause_in_low_power = {}\n\
             wallpaper.lock_screen = {}\n\
             privacy.location = {}\n\
             privacy.camera = {}\n\
             privacy.microphone = {}\n\
             privacy.remember_recent = {}\n\
             privacy.empty_trash_days = {}\n\
             privacy.usage_ping = {}\n\
             privacy.redact_screenshots = {}\n\
             privacy_display.enabled = {}\n\
             privacy_display.passwords = {}\n\
             privacy_display.notifications = {}\n\
             privacy_display.apps = {}\n\
             privacy_display.maximum = {}\n\
             search.index = {}\n\
             search.folders = {}\n\
             defaults.browser = {}\n\
             defaults.search = {}\n\
             machines.open_apps_in = {}\n\
             machines.show = {}\n\
             assistant.use_model = {}\n\
             assistant.url = {}\n\
             assistant.model = {}\n\
             {}{}",
            a.theme.as_str(),
            a.scheme.as_str(),
            a.accent.as_str(),
            a.text_scale,
            a.reduce_motion,
            a.settle_motion,
            a.blur,
            a.panels.top_bar,
            a.panels.overview,
            a.panels.snap_assist,
            d.layout.as_str(),
            d.gaps,
            d.workspaces,
            d.profile.as_str(),
            d.vrr.as_str(),
            d.ready_apps,
            i.natural_scroll,
            i.tap_to_click,
            i.repeat_delay_ms,
            i.repeat_rate,
            n.do_not_disturb,
            n.sounds,
            n.lock_screen_previews,
            p.dim_after_min,
            p.lock_after_min,
            p.suspend_after_min,
            p.low_power.as_str(),
            p.gpu_rendering,
            b.position.as_str(),
            b.autohide,
            b.search,
            b.app_name,
            b.date,
            b.battery,
            b.clock_24h,
            win.corner_radius,
            win.shadows,
            w.kind.as_str(),
            w.path.display(),
            w.url,
            w.fit.as_str(),
            w.color.to_hex(),
            w.color2.to_hex(),
            w.interval_min,
            w.shuffle,
            w.pause_when_covered,
            w.pause_in_low_power,
            w.lock_screen.display(),
            self.privacy.location,
            self.privacy.camera,
            self.privacy.microphone,
            self.privacy.remember_recent,
            self.privacy.empty_trash_days,
            self.privacy.usage_ping,
            self.privacy.redact_screenshots,
            self.privacy_display.enabled,
            self.privacy_display.passwords,
            self.privacy_display.notifications,
            self.privacy_display.apps.join(","),
            self.privacy_display.maximum,
            self.search.index,
            self.search
                .folders
                .iter()
                .map(|f| f.display().to_string())
                .collect::<Vec<_>>()
                .join(","),
            self.defaults.browser,
            self.defaults.search.map_or("", |e| e.as_str()),
            self.machines.open_apps_in,
            self.machines.show,
            self.assistant.use_model,
            self.assistant.url,
            self.assistant.model,
            self.skydive.to_text(),
            self.shortcuts.to_text(),
        )
    }
}
