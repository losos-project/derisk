//! Which monitor is which: by what it says it is, so that it is known again
//! on another connector, and by the connector where that is not enough.

use derisk_settings_model::Monitors as Prefs;
use derisk_words::t;
use mcsapi_compositor::Display;

/// The names of some monitors, in their order.
pub(super) struct Names(Vec<String>);

impl Names {
    pub(super) fn of(displays: &[Display]) -> Self {
        let own = |display: &Display| {
            let is = display.identity();
            Prefs::name(&format!("{} {} {}", is.make(), is.model(), is.serial()))
        };
        let names = displays.iter().map(|display| {
            let name = own(display);
            let same = displays.iter().filter(|other| own(other) == name).count();
            match (name.is_empty(), same) {
                (true, _) => display.connector().to_owned(),
                (false, 1) => name,
                // Two of a kind, and neither says its serial number.
                _ => format!("{name} {}", display.connector()),
            }
        });
        Self(names.collect())
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = &String> {
        self.0.iter()
    }

    /// What a person calls `display`.
    pub(super) fn label(display: &Display, among: &[Display]) -> String {
        let own = |display: &Display| {
            if display.is_built_in() {
                return t!("Built-in screen").to_owned();
            }
            let model = Prefs::name(display.identity().model());
            if model.is_empty() {
                display.connector().to_owned()
            } else {
                model
            }
        };
        let label = own(display);
        let same = among.iter().filter(|other| own(other) == label).count();
        if same > 1 {
            format!("{label} ({})", display.connector())
        } else {
            label
        }
    }
}
