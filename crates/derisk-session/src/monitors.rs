//! Where the monitors are, and what they show, as Settings › Desktop has
//! them. A layout Settings asks for is tried for some seconds, as it may
//! leave nothing to see. Settings keeps it by writing it to its file.

mod layout;
mod naming;
mod watch;

use std::time::{Duration, Instant};

use derisk_settings_model::{Monitors as Prefs, Settings};
use derisk_shell::shell::Monitor;
use derisk_shell_ui::ui::to_rect;
use mcsapi::Geometry;
use mcsapi_compositor::{Command, Display, DisplayLayout, Reserved, canvas::Rect};
use serde_json::Value;

use super::session::Session;
use naming::Names;
use watch::Watch;

/// The connected monitors.
#[derive(Default)]
pub(super) struct Monitors {
    /// The main one first.
    displays: Vec<Display>,
    /// The layout the compositor has.
    asked: DisplayLayout,
    /// One that is tried, and until when.
    trial: Option<(Prefs, Instant)>,
    /// Who waits to hear of a change.
    watches: Vec<Watch>,
    /// The strips runtime panels cover on the main one.
    reserved: Reserved,
}

impl Monitors {
    /// How long a layout is tried: longer than Settings waits for an
    /// answer, in case Settings is no longer there to give one.
    fn trial() -> Duration {
        Duration::from_secs(20)
    }

    /// Whether the main one is the computer's own screen, or might be.
    pub(super) fn main_is_built_in(&self) -> bool {
        self.displays.first().is_none_or(Display::is_built_in)
    }

    pub(super) fn reserve(&mut self, reserved: Reserved) {
        self.reserved = reserved;
    }
}

impl Session {
    /// The layout in force: the one that is tried, or the settings'.
    fn monitor_prefs(&self) -> &Prefs {
        let trial = self.monitors.trial.as_ref().map(|(prefs, _)| prefs);
        trial.unwrap_or(&self.settings.current().monitors)
    }

    /// Takes the monitors that are connected.
    pub(super) fn set_displays(&mut self, displays: &[Display]) {
        self.monitors.displays = displays.to_vec();
        // Before the first tick nobody has read the settings.
        if self.last_tick.is_some() {
            self.arrange_monitors();
        }
    }

    /// Has the compositor lay the monitors out as they should be now.
    /// Called once a second as well, to end what is tried.
    pub(super) fn arrange_monitors(&mut self) {
        self.monitors
            .trial
            .take_if(|(_, until)| *until <= Instant::now());
        let layout = self.monitors.layout(self.monitor_prefs());
        if !self.monitors.displays.is_empty() && layout != self.monitors.asked {
            self.monitors.asked = layout.clone();
            self.commands.push(Command::Displays(layout));
        }
        self.tell_watches();
    }

    /// The settings file was read: what is tried ends when it is what the
    /// file says now.
    pub(super) fn monitors_kept(&mut self, kept: &Prefs) {
        self.monitors.trial.take_if(|(tried, _)| tried == kept);
    }

    /// Tries a layout, and says how the monitors are then.
    pub(super) fn monitors_asked(&mut self, settings: Option<&str>, moved: Option<&str>) -> Value {
        if let Some(text) = settings {
            let mut wanted = Settings::parse(text).0.monitors;
            if let Some(moved) = moved {
                self.monitors.drop_beside(&mut wanted, moved);
            }
            let (tried, described) = self.monitors.describe(wanted);
            let until = Instant::now() + Monitors::trial();
            let kept = tried == self.settings.current().monitors;
            self.monitors.trial = (!kept).then_some((tried, until));
            self.arrange_monitors();
            return described;
        }
        self.monitors.describe(self.monitor_prefs().clone()).1
    }

    /// The main monitor, as the chrome is drawn on it.
    pub(super) fn main_monitor(&self) -> Rect {
        to_rect(self.shell.output())
    }

    /// Shows the shell its monitors, without the strips runtime panels cover
    /// on the main one.
    pub(super) fn apply_output(&mut self) {
        let (w, h) = self.output;
        let whole = Geometry::new((0, 0).into(), (w, h).into());
        let names = Names::of(&self.monitors.displays);
        let displays = self.monitors.displays.iter().zip(names.iter());
        let mut areas: Vec<_> = displays
            .filter_map(|(display, name)| Some((name.as_str(), display.area()?)))
            .collect();
        // The same picture on all of them is one monitor to the shell.
        areas.dedup_by_key(|(_, area)| *area);
        if areas.is_empty() {
            areas.push(("", whole));
        }
        areas[0].1 = self.monitors.reserved.shrink(areas[0].1);
        let monitors = areas.into_iter();
        let monitors = monitors.map(|(name, area)| Monitor::new(name, area));
        let monitors = monitors.collect();
        self.shell
            .set_monitors(monitors, self.settings.touchscreen());
        // A strip along the top edge is the top bar: the shell draws none.
        self.shell.external_bar = self.monitors.reserved.top > 0;
    }
}

#[cfg(test)]
mod tests;
