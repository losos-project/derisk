//! How far each machine in the app's list is.

use crate::{Machine, MachinesModel, Phase};

impl MachinesModel {
    /// How far `machine` is. One the person had started a moment ago is
    /// starting before the keeper says so, and has failed when it never did.
    #[must_use]
    pub fn phase_of(&self, machine: &Machine) -> Phase {
        match (self.started(), machine.phase()) {
            (Some((name, failed)), Phase::Off) if *name == machine.name => {
                if *failed {
                    Phase::Failed
                } else if self.busy.is_some() {
                    Phase::Starting
                } else {
                    Phase::Off
                }
            }
            (_, phase) => phase,
        }
    }

    /// Notes how the start the person asked for ended.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn note_started(&mut self, failed: bool) {
        let started = self.started().map(|(name, _)| (name.clone(), failed));
        self.set_started(started);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_start_that_fails_shows_on_its_machine_alone() {
        let machine = |name: &str| Machine {
            name: name.into(),
            ..Machine::default()
        };
        let mut model = MachinesModel::new();
        assert_eq!(model.phase_of(&machine("work")), Phase::Off);
        model.set_started(Some(("work".into(), false)));
        model.busy = Some("Starting work".into());
        assert_eq!(model.phase_of(&machine("work")), Phase::Starting);
        assert_eq!(model.phase_of(&machine("web")), Phase::Off);
        model.busy = None;
        model.note_started(true);
        assert_eq!(model.phase_of(&machine("work")), Phase::Failed);
        assert_eq!(model.phase_of(&machine("web")), Phase::Off);
    }
}
