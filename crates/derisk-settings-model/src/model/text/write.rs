//! Writing every setting out again, each group of them by itself.

mod programs;

use std::fmt::Display;

use crate::model::{
    Appearance, DesktopPrefs, Input, Notifications, Power, Settings, TopBar, Wallpaper, WindowStyle,
};

/// The settings of the group `name`, a `name.key = value` line for each.
fn group(name: &str, settings: &[(&str, &dyn Display)]) -> String {
    let mut text = String::new();
    for (key, value) in settings {
        text.extend([name, ".", key, " = ", &value.to_string(), "\n"]);
    }
    text
}

impl Settings {
    /// Serializes every setting, one `key = value` per line.
    #[must_use]
    pub fn to_text(&self) -> String {
        [
            "# derisk settings, written by the Settings app.\n".to_owned(),
            self.appearance.lines(),
            self.desktop.lines(),
            self.input.lines(),
            self.notifications.lines(),
            self.power.lines(),
            self.graphics.lines(),
            self.top_bar.lines(),
            self.windows.lines(),
            self.wallpaper.lines(),
            self.privacy.lines(),
            self.privacy_display.lines(),
            self.search.lines(),
            self.defaults.lines(),
            self.machines.lines(),
            self.assistant.lines(),
            self.enhanced_assistance.to_text(),
            self.shortcuts.to_text(),
        ]
        .concat()
    }
}

impl Appearance {
    fn lines(self) -> String {
        group(
            "appearance",
            &[
                ("theme", &self.theme.as_str()),
                ("scheme", &self.scheme.as_str()),
                ("accent", &self.accent.as_str()),
                ("text_scale", &self.text_scale),
                ("reduce_motion", &self.reduce_motion),
                ("settle_motion", &self.settle_motion),
                ("blur", &self.blur),
                ("top_bar_opacity", &self.panels.top_bar),
                ("overview_opacity", &self.panels.overview),
                ("snap_assist_opacity", &self.panels.snap_assist),
            ],
        )
    }
}

impl DesktopPrefs {
    fn lines(self) -> String {
        group(
            "desktop",
            &[
                ("layout", &self.layout.as_str()),
                ("gaps", &self.gaps),
                ("workspaces", &self.workspaces),
                ("profile", &self.profile.as_str()),
                ("vrr", &self.vrr.as_str()),
                ("ready_apps", &self.ready_apps),
            ],
        )
    }
}

impl Input {
    fn lines(self) -> String {
        group(
            "input",
            &[
                ("natural_scroll", &self.natural_scroll),
                ("tap_to_click", &self.tap_to_click),
                ("repeat_delay_ms", &self.repeat_delay_ms),
                ("repeat_rate", &self.repeat_rate),
            ],
        )
    }
}

impl Notifications {
    fn lines(self) -> String {
        group(
            "notifications",
            &[
                ("do_not_disturb", &self.do_not_disturb),
                ("sounds", &self.sounds),
                ("lock_screen_previews", &self.lock_screen_previews),
            ],
        )
    }
}

impl Power {
    fn lines(self) -> String {
        group(
            "power",
            &[
                ("dim_after_min", &self.dim_after_min),
                ("lock_after_min", &self.lock_after_min),
                ("suspend_after_min", &self.suspend_after_min),
                ("low_power", &self.low_power.as_str()),
            ],
        )
    }
}

impl TopBar {
    fn lines(self) -> String {
        group(
            "top_bar",
            &[
                ("position", &self.position.as_str()),
                ("autohide", &self.autohide),
                ("notch", &self.notch()),
                ("search", &self.shows.search),
                ("app_name", &self.shows.app_name),
                ("date", &self.clock.date),
                ("battery", &self.shows.battery),
                ("clock_24h", &self.clock.hours_24),
            ],
        )
    }
}

impl WindowStyle {
    fn lines(self) -> String {
        group(
            "windows",
            &[
                ("corner_radius", &self.corner_radius),
                ("shadows", &self.shadows),
            ],
        )
    }
}

impl Wallpaper {
    fn lines(&self) -> String {
        group(
            "wallpaper",
            &[
                ("kind", &self.kind.as_str()),
                ("path", &self.path.display()),
                ("url", &self.url),
                ("fit", &self.fit.as_str()),
                ("color", &self.color.to_hex()),
                ("color2", &self.color2.to_hex()),
                ("interval_min", &self.interval_min),
                ("shuffle", &self.shuffle),
                ("pause_when_covered", &self.pause_when_covered),
                ("pause_in_low_power", &self.pause_in_low_power),
                ("lock_screen", &self.lock_screen.display()),
            ],
        )
    }
}
