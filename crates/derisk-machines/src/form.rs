//! The new-machine form's fields, and what is wrong with them.

use crate::{Label, Machine, MachinesModel, setup};
use derisk_words::t;

/// What memory a machine may have, in MiB.
pub const MEMORY_MIB: std::ops::RangeInclusive<u32> = 256..=262_144;
/// How many processors a machine may have.
pub const CPUS: std::ops::RangeInclusive<u32> = 1..=256;
/// How large a disk a machine may have, in GiB.
pub const DISK_GIB: std::ops::RangeInclusive<u32> = 1..=65_536;

/// The new-machine form.
#[derive(Clone, Debug)]
pub struct NewMachine {
    /// What to call it.
    pub name: String,
    /// Which of the templates to make it from.
    pub template: usize,
    /// The colour its windows are drawn in.
    pub label: Label,
    /// Memory, in MiB.
    pub memory_mib: u32,
    /// Processors.
    pub cpus: u32,
    /// Disk, in GiB.
    pub disk_gib: u32,
}

impl MachinesModel {
    /// Opens the new-machine form.
    pub fn open_form(&mut self) {
        self.form = Some(NewMachine::new(&self.machines));
    }
}

impl NewMachine {
    /// A form with a name and label no machine of `machines` has.
    ///
    /// The first label nobody uses yet, so two machines made one after the
    /// other do not look alike.
    #[must_use]
    pub fn new(machines: &[Machine]) -> Self {
        let label = Label::ALL
            .into_iter()
            .find(|label| machines.iter().all(|m| m.label != *label))
            .unwrap_or_default();
        let name = (1..=machines.len() + 1)
            .map(|n| {
                if n == 1 {
                    "work".to_owned()
                } else {
                    format!("work-{n}")
                }
            })
            .find(|name| machines.iter().all(|m| &m.name != name))
            .unwrap_or_default();
        Self {
            name,
            template: 0,
            label,
            // pm's own defaults.
            memory_mib: 2048,
            cpus: 2,
            disk_gib: 32,
        }
    }

    /// Why the form cannot be submitted yet, if it cannot.
    #[must_use]
    pub fn problem(&self, machines: &[Machine]) -> Option<&'static str> {
        if !setup::valid_name(&self.name) {
            Some(t!(
                "A name is a lowercase letter, then up to 31 lowercase letters, digits and \
                 hyphens"
            ))
        } else if machines.iter().any(|m| m.name == self.name) {
            Some(t!("There is a machine with that name already"))
        } else if !MEMORY_MIB.contains(&self.memory_mib) {
            Some(t!("Memory is 256 to 262144 MiB"))
        } else if !CPUS.contains(&self.cpus) {
            Some(t!("Processors are 1 to 256"))
        } else if !DISK_GIB.contains(&self.disk_gib) {
            Some(t!("Disk is 1 to 65536 GiB"))
        } else {
            None
        }
    }
}
