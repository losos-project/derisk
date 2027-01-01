//! The monitors, as the Desktop page shows and changes them.
//!
//! The page asks the session over the agent socket ([`Answer::next`]). A
//! change is tried there, and goes back after some seconds unless the
//! settings file says the same by then ([`SettingsApp::keep_monitors`]).

mod answer;
mod change;

use std::time::{Duration, Instant};

use derisk_settings_model::{Monitors, ScreenMode, Settings};
use derisk_words::t;
use mcsapi_ui::{Error, error::miette::MietteDiagnostic};
use serde_json::Value;

use crate::SettingsApp;

pub use change::Change;

/// A connected monitor.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Monitor {
    name: String,
    label: String,
    modes: Vec<ScreenMode>,
    mode: ScreenMode,
    area: Option<[i32; 4]>,
}

impl Monitor {
    /// Which one it is, as in [`Monitors::known`].
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// What a person calls it.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Every mode it can show.
    #[must_use]
    pub fn modes(&self) -> &[ScreenMode] {
        &self.modes
    }

    /// The mode it shows.
    #[must_use]
    pub fn mode(&self) -> ScreenMode {
        self.mode
    }

    /// Its left and top edge, width and height on the desktop; `None`
    /// while it is off.
    #[must_use]
    pub fn area(&self) -> Option<[i32; 4]> {
        self.area
    }
}

/// What the session says about the monitors.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Answer {
    layout: Monitors,
    monitors: Vec<Monitor>,
    /// The answer as it came.
    told: Value,
}

/// A change that goes back unless it is kept.
#[derive(Clone, Debug)]
struct Trial {
    before: Monitors,
    until: Instant,
}

/// What the page knows about the monitors.
#[derive(Clone, Debug, Default)]
pub struct MonitorsUi {
    now: Answer,
    chosen: Option<String>,
    trial: Option<Trial>,
}

impl MonitorsUi {
    /// How long a change waits to be kept.
    #[must_use]
    pub fn trial() -> Duration {
        Duration::from_secs(15)
    }

    /// Takes what the session says. Whether that is anything new.
    pub fn answered(&mut self, answer: Answer) -> bool {
        let new = self.now != answer;
        self.now = answer;
        new
    }

    /// Takes the answer to `change`, which waits to be kept if it is one
    /// that may leave nothing to see.
    pub fn changed(&mut self, change: &Change, answer: Answer) {
        if change.asks() {
            self.trial = Some(Trial {
                before: self.now.layout.clone(),
                until: Instant::now() + Self::trial(),
            });
        }
        self.now = answer;
    }

    /// What the session said last.
    #[must_use]
    pub fn now(&self) -> &Answer {
        &self.now
    }

    /// The connected monitors, the main one first.
    #[must_use]
    pub fn monitors(&self) -> &[Monitor] {
        &self.now.monitors
    }

    /// The layout in force.
    #[must_use]
    pub fn layout(&self) -> &Monitors {
        &self.now.layout
    }

    /// The monitor whose rows show: the one picked, or the main one.
    #[must_use]
    pub fn chosen(&self) -> Option<&Monitor> {
        let chosen = self.chosen.as_deref();
        let mut monitors = self.now.monitors.iter();
        let picked = monitors.find(|m| Some(m.name.as_str()) == chosen);
        picked.or_else(|| self.now.monitors.first())
    }

    /// Shows the rows of the monitor `name`.
    pub fn choose(&mut self, name: &str) {
        self.chosen = Some(name.to_owned());
    }

    /// How many seconds are left to keep a change; `None` when none waits.
    #[must_use]
    pub fn left(&self) -> Option<u64> {
        let until = self.trial.as_ref()?.until;
        let left = until.saturating_duration_since(Instant::now());
        Some(left.as_millis().div_ceil(1000).try_into().unwrap_or(0))
    }

    /// Ends the wait, with the change kept.
    pub fn keep(&mut self) {
        self.trial = None;
    }

    /// Ends the wait and says what to go back to.
    pub fn back(&mut self) -> Option<Change> {
        Some(Change::at_once(self.trial.take()?.before))
    }
}

impl SettingsApp {
    /// Says that the monitors could not be laid out, and `why`.
    pub fn monitors_failed(&mut self, why: String) {
        let why = Error::new(MietteDiagnostic::new(why));
        self.fail(why.context(t!("Could not change the monitors")));
    }

    /// Writes a layout of the monitors to the file, and nothing else that
    /// was edited.
    pub fn keep_monitors(&mut self, layout: &Monitors) {
        let edited = std::mem::replace(&mut self.settings, self.saved.clone());
        self.settings.monitors = layout.clone();
        self.save();
        self.settings = Settings {
            monitors: layout.clone(),
            ..edited
        };
    }
}

#[cfg(test)]
mod tests;
