//! What a person changes about the monitors.

use derisk_settings_model::{MonitorPrefs, MonitorUse, Monitors, ScreenMode};

use super::MonitorsUi;

/// A layout to ask the session for.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    layout: Monitors,
    moved: Option<String>,
    asks: bool,
}

impl Change {
    /// A layout that is kept without a question.
    pub(super) fn at_once(layout: Monitors) -> Self {
        Self {
            layout,
            moved: None,
            asks: false,
        }
    }

    /// Every monitor as it is to be.
    #[must_use]
    pub fn layout(&self) -> &Monitors {
        &self.layout
    }

    /// The one that was dropped where it is, and goes beside the nearest.
    #[must_use]
    pub fn moved(&self) -> Option<&str> {
        self.moved.as_deref()
    }

    /// Whether it goes back unless the person says to keep it, as it may
    /// leave them with nothing to see.
    #[must_use]
    pub fn asks(&self) -> bool {
        self.asks
    }
}

impl MonitorsUi {
    /// The layout with the monitor `name` edited.
    fn with(&self, name: &str, edit: impl FnOnce(MonitorPrefs) -> MonitorPrefs) -> Change {
        let mut layout = self.layout().clone();
        layout.put(edit(layout.get(name)));
        Change::at_once(layout)
    }

    /// Drops the monitor `name` with its corner at `corner`.
    #[must_use]
    pub fn drop_at(&self, name: &str, corner: (i32, i32)) -> Change {
        Change {
            moved: Some(name.to_owned()),
            ..self.with(name, |monitor| monitor.placed(Some(corner)))
        }
    }

    /// Shows `mode` on the monitor `name`.
    #[must_use]
    pub fn show(&self, name: &str, mode: ScreenMode) -> Change {
        Change {
            asks: true,
            ..self.with(name, |monitor| monitor.showing(Some(mode)))
        }
    }

    /// Makes the monitor `name` the main one.
    #[must_use]
    pub fn make_main(&self, name: &str) -> Change {
        let mut layout = self.layout().clone();
        // Those that are not connected stay the main one of their desk.
        for monitor in self.monitors().iter().filter(|m| m.area().is_some()) {
            let used = if monitor.name() == name {
                MonitorUse::Main
            } else {
                MonitorUse::On
            };
            layout.put(layout.get(monitor.name()).used_as(used));
        }
        Change::at_once(layout)
    }

    /// Turns the monitor `name` on or off.
    #[must_use]
    pub fn turn(&self, name: &str, on: bool) -> Change {
        let used = if on { MonitorUse::On } else { MonitorUse::Off };
        Change {
            asks: true,
            ..self.with(name, |monitor| monitor.used_as(used))
        }
    }

    /// Shows the same picture on every monitor, or a part of the desktop on
    /// each.
    #[must_use]
    pub fn mirror(&self, on: bool) -> Change {
        let mut layout = self.layout().clone();
        layout.mirror(on);
        Change::at_once(layout)
    }
}
