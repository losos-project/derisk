//! Which machine apps from the desktop open in, and words about a machine.

use crate::{Machine, MachinesModel};
use derisk_words::t;

impl MachinesModel {
    /// Makes `machine` the one apps from the desktop open in (or, with
    /// `here` false, none), keeping the rest of the settings file.
    pub fn set_open_apps_in(&mut self, machine: &Machine, here: bool) {
        let value = if here {
            machine.name.clone()
        } else {
            String::new()
        };
        match save(&value) {
            Ok(()) => self.open_apps_in = value,
            Err(error) => self.status = Some(Err(error)),
        }
    }
}

/// Sets which machine apps open in, keeping the rest of the settings file.
fn save(machine: &str) -> Result<(), String> {
    let path = derisk_settings_model::default_path()
        .ok_or_else(|| t!("There is no config directory to save the setting in").to_owned())?;
    let (mut settings, _) = derisk_settings_model::Settings::load(&path).map_err(|e| {
        t!(
            "Cannot read %{path}: %{error}",
            path = path.display(),
            error = e
        )
    })?;
    machine.clone_into(&mut settings.machines.open_apps_in);
    settings.save(&path).map_err(|e| {
        t!(
            "Cannot save %{path}: %{error}",
            path = path.display(),
            error = e
        )
    })
}

/// What a machine was made from, for its card.
#[must_use]
pub fn made_from(machine: &Machine) -> String {
    machine
        .template
        .as_ref()
        .map_or_else(|| t!("Not made by pm").to_owned(), |t| t.name.clone())
}

/// Why a machine can or cannot be removed, under the Remove card's title.
#[must_use]
pub fn remove_note(machine: &Machine) -> &'static str {
    if !machine.from_pm() {
        t!("Only a machine pm made can be removed here.")
    } else if machine.state.is_active() {
        t!("Shut it down first.")
    } else {
        t!("Its files go with it and cannot be brought back.")
    }
}

/// Whether a machine can be removed: pm removes a machine with its disk, so
/// only a machine pm made, whose disk is pm's to remove, and only while off.
#[must_use]
pub fn removable(machine: &Machine) -> bool {
    machine.from_pm() && !machine.state.is_active()
}
