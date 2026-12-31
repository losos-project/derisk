//! What can be asked of a machine now, from its page and from the menus.

use crate::{Act, Confirm, Machine, MachinesModel, removable};

impl MachinesModel {
    /// Whether `machine` can be asked to do `act` now.
    #[must_use]
    pub fn can(&self, act: Act, machine: &Machine) -> bool {
        let running = machine.state.is_active();
        self.busy.is_none()
            && match act {
                Act::Start => !running,
                Act::ShutDown | Act::ForceOff => running,
                Act::Remove => removable(machine),
            }
    }

    /// Has the machine shown do `act`. What loses something is a question
    /// first, which [`MachinesModel::confirm`] then holds.
    pub fn ask(&mut self, act: Act) {
        let Some(machine) = self.shown().filter(|machine| self.can(act, machine)) else {
            return;
        };
        match act {
            Act::Start | Act::ShutDown => self.act(act, &machine),
            Act::ForceOff => self.confirm = Some(Confirm::ForceOff(machine.name)),
            Act::Remove => self.confirm = Some(Confirm::Remove(machine.name)),
        }
    }
}
