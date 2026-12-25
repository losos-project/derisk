//! Setting one key from its text value.

use std::path::PathBuf;

use super::{parse_bool, parse_in};

use crate::{
    assistant::{model_name, model_server_url},
    model::{
        Accent, BarPosition, ColorScheme, Fit, Layout, LowPower, Profile, Rgb, Settings, ThemeId,
        Vrr, WallpaperKind, machine_name, privacy::app_id, web_background_url,
    },
};

impl Settings {
    /// Sets one key from its text value. Returns `false` if the key is
    /// unknown or the value is invalid, leaving the setting unchanged.
    pub fn set(&mut self, key: &str, value: &str) -> bool {
        fn put<T>(slot: &mut T, value: Option<T>) -> bool {
            value.map(|v| *slot = v).is_some()
        }
        let (a, d, i, n, p) = (
            &mut self.appearance,
            &mut self.desktop,
            &mut self.input,
            &mut self.notifications,
            &mut self.power,
        );
        let (b, win, w) = (&mut self.top_bar, &mut self.windows, &mut self.wallpaper);
        let pv = &mut self.privacy;
        if let Some(id) = key.strip_prefix("shortcut.") {
            return self.shortcuts.set_text(id, value);
        }
        if let Some(key) = key.strip_prefix("skydive.") {
            return self.skydive.set(key, value);
        }
        match key {
            "appearance.theme" => put(&mut a.theme, ThemeId::parse(value)),
            "appearance.scheme" => put(&mut a.scheme, ColorScheme::parse(value)),
            "appearance.accent" => put(&mut a.accent, Accent::parse(value)),
            "appearance.text_scale" => put(&mut a.text_scale, parse_in(value, 0.75, 2.0)),
            "appearance.reduce_motion" => put(&mut a.reduce_motion, parse_bool(value)),
            "appearance.settle_motion" => put(&mut a.settle_motion, parse_bool(value)),
            "appearance.blur" => put(&mut a.blur, parse_in(value, 0, 10)),
            "appearance.top_bar_opacity" => put(&mut a.panels.top_bar, parse_in(value, 20, 100)),
            "appearance.overview_opacity" => put(&mut a.panels.overview, parse_in(value, 20, 100)),
            "appearance.snap_assist_opacity" => {
                put(&mut a.panels.snap_assist, parse_in(value, 20, 100))
            }
            "desktop.layout" => put(&mut d.layout, Layout::parse(value)),
            "desktop.gaps" => put(&mut d.gaps, parse_in(value, 0, 64)),
            "desktop.workspaces" => put(&mut d.workspaces, parse_in(value, 1, 9)),
            "desktop.profile" => put(&mut d.profile, Profile::parse(value)),
            "desktop.vrr" => put(&mut d.vrr, Vrr::parse(value)),
            "desktop.ready_apps" => put(&mut d.ready_apps, parse_bool(value)),
            "input.natural_scroll" => put(&mut i.natural_scroll, parse_bool(value)),
            "input.tap_to_click" => put(&mut i.tap_to_click, parse_bool(value)),
            "input.repeat_delay_ms" => put(&mut i.repeat_delay_ms, parse_in(value, 100, 1000)),
            "input.repeat_rate" => put(&mut i.repeat_rate, parse_in(value, 1, 60)),
            "notifications.do_not_disturb" => put(&mut n.do_not_disturb, parse_bool(value)),
            "notifications.sounds" => put(&mut n.sounds, parse_bool(value)),
            "notifications.lock_screen_previews" => {
                put(&mut n.lock_screen_previews, parse_bool(value))
            }
            "power.dim_after_min" => put(&mut p.dim_after_min, parse_in(value, 0, 240)),
            "power.lock_after_min" => put(&mut p.lock_after_min, parse_in(value, 0, 240)),
            "power.suspend_after_min" => put(&mut p.suspend_after_min, parse_in(value, 0, 240)),
            "power.low_power" => put(&mut p.low_power, LowPower::parse(value)),
            "power.gpu_rendering" => put(&mut p.gpu_rendering, parse_bool(value)),
            "top_bar.position" => put(&mut b.position, BarPosition::parse(value)),
            "top_bar.autohide" => put(&mut b.autohide, parse_bool(value)),
            "top_bar.search" => put(&mut b.search, parse_bool(value)),
            "top_bar.app_name" => put(&mut b.app_name, parse_bool(value)),
            "top_bar.date" => put(&mut b.date, parse_bool(value)),
            "top_bar.battery" => put(&mut b.battery, parse_bool(value)),
            "top_bar.clock_24h" => put(&mut b.clock_24h, parse_bool(value)),
            "windows.corner_radius" => put(&mut win.corner_radius, parse_in(value, 0, 20)),
            "windows.shadows" => put(&mut win.shadows, parse_bool(value)),
            "wallpaper.kind" => put(&mut w.kind, WallpaperKind::parse(value)),
            // Empty means none; anything else must be absolute, because the
            // session and the Settings app run from different directories.
            "wallpaper.path" => put(
                &mut w.path,
                Some(PathBuf::from(value)).filter(|p| value.is_empty() || p.is_absolute()),
            ),
            // Empty means none.
            "wallpaper.url" => put(
                &mut w.url,
                Some(value.to_owned()).filter(|u| u.is_empty() || web_background_url(u)),
            ),
            "wallpaper.fit" => put(&mut w.fit, Fit::parse(value)),
            "wallpaper.color" => put(&mut w.color, Rgb::parse(value)),
            "wallpaper.color2" => put(&mut w.color2, Rgb::parse(value)),
            "wallpaper.interval_min" => put(&mut w.interval_min, parse_in(value, 1, 1440)),
            "wallpaper.shuffle" => put(&mut w.shuffle, parse_bool(value)),
            "wallpaper.pause_when_covered" => put(&mut w.pause_when_covered, parse_bool(value)),
            "wallpaper.pause_in_low_power" => put(&mut w.pause_in_low_power, parse_bool(value)),
            "wallpaper.lock_screen" => put(
                &mut w.lock_screen,
                Some(PathBuf::from(value)).filter(|p| value.is_empty() || p.is_absolute()),
            ),
            "privacy.location" => put(&mut pv.location, parse_bool(value)),
            "privacy.camera" => put(&mut pv.camera, parse_bool(value)),
            "privacy.microphone" => put(&mut pv.microphone, parse_bool(value)),
            "privacy.remember_recent" => put(&mut pv.remember_recent, parse_bool(value)),
            "privacy.empty_trash_days" => put(&mut pv.empty_trash_days, parse_in(value, 0, 365)),
            "privacy.usage_ping" => put(&mut pv.usage_ping, parse_bool(value)),
            "privacy.redact_screenshots" => put(&mut pv.redact_screenshots, parse_bool(value)),
            "privacy_display.enabled" => put(&mut self.privacy_display.enabled, parse_bool(value)),
            "privacy_display.passwords" => {
                put(&mut self.privacy_display.passwords, parse_bool(value))
            }
            "privacy_display.notifications" => {
                put(&mut self.privacy_display.notifications, parse_bool(value))
            }
            "privacy_display.maximum" => put(&mut self.privacy_display.maximum, parse_bool(value)),
            // Comma-separated app IDs; empty means none.
            "privacy_display.apps" => put(
                &mut self.privacy_display.apps,
                value
                    .split(',')
                    .map(str::trim)
                    .filter(|id| !id.is_empty())
                    .map(|id| app_id(id).then(|| id.to_owned()))
                    .collect::<Option<Vec<_>>>(),
            ),
            "search.index" => put(&mut self.search.index, parse_bool(value)),
            // Comma-separated absolute paths; empty means home alone.
            "search.folders" => put(
                &mut self.search.folders,
                value
                    .split(',')
                    .map(str::trim)
                    .filter(|p| !p.is_empty())
                    .map(|p| Some(PathBuf::from(p)).filter(|p| p.is_absolute()))
                    .collect::<Option<Vec<_>>>(),
            ),
            // A desktop file ID, which is a file name: never a path.
            "defaults.browser" => put(
                &mut self.defaults.browser,
                Some(value.to_owned()).filter(|v| {
                    v.is_empty() || (v.ends_with(".desktop") && !v.contains(['/', ';', '\\']))
                }),
            ),
            "machines.open_apps_in" => put(
                &mut self.machines.open_apps_in,
                Some(value.to_owned()).filter(|v| v.is_empty() || machine_name(v)),
            ),
            "machines.show" => put(&mut self.machines.show, parse_bool(value)),
            "assistant.use_model" => put(&mut self.assistant.use_model, parse_bool(value)),
            "assistant.url" => put(
                &mut self.assistant.url,
                Some(value.trim_end_matches('/').to_owned()).filter(|u| model_server_url(u)),
            ),
            "assistant.model" => put(
                &mut self.assistant.model,
                Some(value.to_owned()).filter(|m| model_name(m)),
            ),
            "defaults.search" => put(
                &mut self.defaults.search,
                if value.is_empty() {
                    Some(None)
                } else {
                    crate::choice::SearchEngine::parse(value).map(Some)
                },
            ),
            _ => false,
        }
    }
}
