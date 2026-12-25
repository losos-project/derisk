//! The LosOS boxes machine: finding the one that runs, and running a search
//! in it.

use std::time::Duration;

use derisk_machines::{Hypervisor, Machine, Manager, Program, State};
use serde_json::Value;
use tracing::debug;

/// The template of the LosOS boxes machine (losos-desktop's
/// `nixos/guest/boxes.nix`), which pm records on the machine.
pub const TEMPLATE: &str = "losos-boxes";

/// What runs the search in that machine: `losos-boxes search` as the
/// machine's user, on that user's bus, where `losos` finds its tokens. The
/// guest agent runs a program as root with an empty environment and needs
/// its full path.
pub const IN_MACHINE: &str = "/run/current-system/sw/bin/losos-boxes-search";

/// How long one search may take before its answer is given up on.
const WAIT: Duration = Duration::from_secs(10);

/// The two connections a search takes.
#[derive(Default)]
pub(super) struct BoxesMachine {
    /// Lists the machines, which anybody may.
    looking: Option<Hypervisor>,
    /// Runs the search in one.
    manager: Manager,
}

impl BoxesMachine {
    /// The rows a search for `text` finds: none when the machine is off.
    pub(super) fn search(&mut self, text: &str) -> Result<Vec<Value>, String> {
        let machines = self.machines();
        match Self::running(machines, &mut self.manager) {
            Some((machine, hypervisor)) => Self::search_in(hypervisor, &machine, text),
            None => Ok(Vec::new()),
        }
    }

    fn machines(&mut self) -> Vec<Machine> {
        if self.looking.is_none() {
            self.looking = Hypervisor::open_read_only().ok();
        }
        let Some(looking) = &self.looking else {
            return Vec::new();
        };
        let listed = looking.machines().map(Iterator::collect);
        listed.unwrap_or_else(|e| {
            // libvirtd went away; opened again for the next search.
            debug!(error = %e, "libvirt did not list the machines");
            self.looking = None;
            self.manager.close();
            Vec::new()
        })
    }

    /// The LosOS boxes machine that is running now, if one is, and the
    /// connection to run the search in it. A machine that is off is not
    /// started for a search, and where polkit would ask for a password
    /// there is no connection: the person only typed.
    fn running(machines: Vec<Machine>, manager: &mut Manager) -> Option<(String, &Hypervisor)> {
        let running = machines.into_iter().find(|m| {
            m.state == State::Running && m.template.as_ref().is_some_and(|t| t.name == TEMPLATE)
        })?;
        Some((running.name, manager.for_desktop()?))
    }

    /// Runs the search in the LosOS boxes machine.
    fn search_in(hypervisor: &Hypervisor, machine: &str, text: &str) -> Result<Vec<Value>, String> {
        let program = Program {
            path: IN_MACHINE.into(),
            args: vec![text.to_owned()],
            env: Vec::new(),
            capture_output: true,
            input: Vec::new(),
        };
        let exit = hypervisor
            .run(machine, &program, WAIT)
            .map_err(|e| e.to_string())?;
        if !exit.success() {
            return Err(String::from_utf8_lossy(&exit.stderr).trim().to_owned());
        }
        Self::hits(&exit.stdout)
    }

    /// The rows in `losos-boxes search`'s output, `{"hits": [...]}`.
    fn hits(out: &[u8]) -> Result<Vec<Value>, String> {
        let printed: Value = serde_json::from_slice(out).map_err(|e| e.to_string())?;
        Ok(printed["hits"].as_array().cloned().unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use derisk_machines::TemplateRef;
    use serde_json::json;

    use super::*;

    #[test]
    fn reads_the_rows_printed() {
        let out = br#"{"hits":[{"box":"mattbox","title":"budget.md"}]}"#;
        assert_eq!(
            BoxesMachine::hits(out).unwrap(),
            [json!({"box": "mattbox", "title": "budget.md"})]
        );
        assert_eq!(BoxesMachine::hits(b"{}").unwrap(), Vec::<Value>::new());
        assert!(BoxesMachine::hits(b"not json").is_err());
    }

    /// A LosOS boxes machine in `state`.
    fn boxes(state: State) -> Vec<Machine> {
        vec![Machine {
            template: Some(TemplateRef {
                name: TEMPLATE.into(),
                digest: String::new(),
            }),
            state,
            ..Machine::default()
        }]
    }

    #[test]
    fn typing_opens_no_connection_without_a_box_or_where_polkit_would_ask() {
        let mut granted = Manager::with(|| panic!("opened a connection"), || true);
        assert!(BoxesMachine::running(vec![Machine::default()], &mut granted).is_none());
        assert!(BoxesMachine::running(boxes(State::Off), &mut granted).is_none());

        let mut polkit_asks = Manager::with(|| panic!("opened a connection"), || false);
        assert!(BoxesMachine::running(boxes(State::Running), &mut polkit_asks).is_none());
    }

    #[test]
    #[should_panic(expected = "opened a connection")]
    fn an_administrators_box_is_searched() {
        let mut granted = Manager::with(|| panic!("opened a connection"), || true);
        BoxesMachine::running(boxes(State::Running), &mut granted);
    }
}
