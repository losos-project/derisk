//! Setting one key from its text value.
//!
//! A key is `group.name`, and each group of settings takes its own names.

mod programs;
mod screens;

use std::path::PathBuf;

use super::{parse_bool, parse_in};

use crate::model::{
    Accent, Appearance, BarPosition, ColorScheme, DesktopPrefs, Fit, Input, Layout, LowPower,
    Notch, Notifications, Power, Rgb, Settings, ThemeId, TopBar, Vrr, Wallpaper, WallpaperKind,
    WindowStyle, web_background_url,
};

/// Puts `value` in `slot`, if there is one. Whether there was.
fn put<T>(slot: &mut T, value: Option<T>) -> bool {
    value.map(|v| *slot = v).is_some()
}

/// A path, which must be absolute, because the session and the Settings app
/// run from different directories. Empty means none.
fn path(value: &str) -> Option<PathBuf> {
    Some(PathBuf::from(value)).filter(|p| value.is_empty() || p.is_absolute())
}

/// The comma-separated items of `value`, if `read` takes every one of them.
/// Empty means none.
fn list<T>(value: &str, read: impl Fn(&str) -> Option<T>) -> Option<Vec<T>> {
    let items = value.split(',').map(str::trim);
    items.filter(|item| !item.is_empty()).map(read).collect()
}

impl Settings {
    /// Sets one key from its text value. Returns `false` if the key is
    /// unknown or the value is invalid, leaving the setting unchanged.
    pub fn set(&mut self, key: &str, value: &str) -> bool {
        let Some((group, name)) = key.split_once('.') else {
            return false;
        };
        match group {
            "appearance" => self.appearance.set(name, value),
            "desktop" => self.desktop.set(name, value),
            "monitors" => self.monitors.set(name, value),
            "input" => self.input.set(name, value),
            "notifications" => self.notifications.set(name, value),
            "power" => self.power.set(name, value),
            // Kept apps off the graphics card, which every app uses now.
            "graphics" => name == "off",
            "top_bar" => self.top_bar.set(name, value),
            "windows" => self.windows.set(name, value),
            "wallpaper" => self.wallpaper.set(name, value),
            "privacy" => self.privacy.set(name, value),
            "privacy_display" => self.privacy_display.set(name, value),
            "search" => self.search.set(name, value),
            "defaults" => self.defaults.set(name, value),
            "machines" => self.machines.set(name, value),
            "assistant" => self.assistant.set(name, value),
            // It was called Skydive, and settings saved then keep that name.
            "enhanced_assistance" | "skydive" => self.enhanced_assistance.set(name, value),
            "shortcut" => self.shortcuts.set_text(name, value),
            _ => false,
        }
    }
}

impl Appearance {
    fn set(&mut self, name: &str, value: &str) -> bool {
        match name {
            "theme" => put(&mut self.theme, ThemeId::parse(value)),
            "scheme" => put(&mut self.scheme, ColorScheme::parse(value)),
            "accent" => put(&mut self.accent, Accent::parse(value)),
            "text_scale" => put(&mut self.text_scale, parse_in(value, 0.75, 2.0)),
            "reduce_motion" => put(&mut self.reduce_motion, parse_bool(value)),
            "settle_motion" => put(&mut self.settle_motion, parse_bool(value)),
            "blur" => put(&mut self.blur, parse_in(value, 0, 10)),
            "top_bar_opacity" => put(&mut self.panels.top_bar, parse_in(value, 20, 100)),
            "overview_opacity" => put(&mut self.panels.overview, parse_in(value, 20, 100)),
            "snap_assist_opacity" => put(&mut self.panels.snap_assist, parse_in(value, 20, 100)),
            _ => false,
        }
    }
}

impl DesktopPrefs {
    fn set(&mut self, name: &str, value: &str) -> bool {
        match name {
            "layout" => put(&mut self.layout, Layout::parse(value)),
            "gaps" => put(&mut self.gaps, parse_in(value, 0, 64)),
            "workspaces" => put(&mut self.workspaces, parse_in(value, 1, 9)),
            // Never did anything; the monitors have their own group.
            "profile" => true,
            "vrr" => put(&mut self.vrr, Vrr::parse(value)),
            "ready_apps" => put(&mut self.ready_apps, parse_bool(value)),
            _ => false,
        }
    }
}

impl Input {
    fn set(&mut self, name: &str, value: &str) -> bool {
        match name {
            "natural_scroll" => put(&mut self.natural_scroll, parse_bool(value)),
            "tap_to_click" => put(&mut self.tap_to_click, parse_bool(value)),
            "repeat_delay_ms" => put(&mut self.repeat_delay_ms, parse_in(value, 100, 1000)),
            "repeat_rate" => put(&mut self.repeat_rate, parse_in(value, 1, 60)),
            _ => false,
        }
    }
}

impl Notifications {
    fn set(&mut self, name: &str, value: &str) -> bool {
        match name {
            "do_not_disturb" => put(&mut self.do_not_disturb, parse_bool(value)),
            "sounds" => put(&mut self.sounds, parse_bool(value)),
            "lock_screen_previews" => put(&mut self.lock_screen_previews, parse_bool(value)),
            _ => false,
        }
    }
}

impl Power {
    fn set(&mut self, name: &str, value: &str) -> bool {
        match name {
            "dim_after_min" => put(&mut self.dim_after_min, parse_in(value, 0, 240)),
            "lock_after_min" => put(&mut self.lock_after_min, parse_in(value, 0, 240)),
            "suspend_after_min" => put(&mut self.suspend_after_min, parse_in(value, 0, 240)),
            "low_power" => put(&mut self.low_power, LowPower::parse(value)),
            // Drew the whole desktop with the card, which only apps use now.
            "gpu_rendering" => parse_bool(value).is_some(),
            _ => false,
        }
    }
}

impl TopBar {
    fn set(&mut self, name: &str, value: &str) -> bool {
        match name {
            "position" => put(&mut self.position, BarPosition::parse(value)),
            "autohide" => put(&mut self.autohide, parse_bool(value)),
            "notch" => Notch::parse(value)
                .map(|notch| self.set_notch(notch))
                .is_some(),
            "search" => put(&mut self.shows.search, parse_bool(value)),
            "app_name" => put(&mut self.shows.app_name, parse_bool(value)),
            "date" => put(&mut self.clock.date, parse_bool(value)),
            "battery" => put(&mut self.shows.battery, parse_bool(value)),
            "clock_24h" => put(&mut self.clock.hours_24, parse_bool(value)),
            _ => false,
        }
    }
}

impl WindowStyle {
    fn set(&mut self, name: &str, value: &str) -> bool {
        match name {
            "corner_radius" => put(&mut self.corner_radius, parse_in(value, 0, 20)),
            "shadows" => put(&mut self.shadows, parse_bool(value)),
            _ => false,
        }
    }
}

impl Wallpaper {
    fn set(&mut self, name: &str, value: &str) -> bool {
        match name {
            "kind" => put(&mut self.kind, WallpaperKind::parse(value)),
            "path" => put(&mut self.path, path(value)),
            // Empty means none.
            "url" => put(
                &mut self.url,
                Some(value.to_owned()).filter(|u| u.is_empty() || web_background_url(u)),
            ),
            "fit" => put(&mut self.fit, Fit::parse(value)),
            "color" => put(&mut self.color, Rgb::parse(value)),
            "color2" => put(&mut self.color2, Rgb::parse(value)),
            "interval_min" => put(&mut self.interval_min, parse_in(value, 1, 1440)),
            "shuffle" => put(&mut self.shuffle, parse_bool(value)),
            "pause_when_covered" => put(&mut self.pause_when_covered, parse_bool(value)),
            "pause_in_low_power" => put(&mut self.pause_in_low_power, parse_bool(value)),
            "lock_screen" => put(&mut self.lock_screen, path(value)),
            _ => false,
        }
    }
}
