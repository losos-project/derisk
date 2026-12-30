//! The machines on this computer: which there are, and starting and stopping
//! them.

mod program;
mod watch;

use losos_machines::{Error as Failure, Machines};
pub use program::{Exit, Program};
pub use watch::watch;

use crate::{Agent, Error, Machine, Result, State};

/// Every machine on this computer, over the bus to `LosOS`'s keeper of them
/// ([`losos_machines`]).
///
/// [`Hypervisor::open_read_only`] needs no permission at all, which is
/// enough to list machines and find one by its vsock address.
/// [`Hypervisor::open`] can also start and stop them and run programs in
/// them; polkit lets administrators do it (LosOS's rule) and asks everyone
/// else for an administrator's password.
pub struct Hypervisor {
    machines: Machines,
}

impl Hypervisor {
    /// To look at the machines only.
    ///
    /// # Errors
    /// When what runs them does not answer.
    pub fn open_read_only() -> Result<Hypervisor> {
        let machines = Machines::look()?;
        Ok(Hypervisor { machines })
    }

    /// To change things too.
    ///
    /// # Errors
    /// When what runs them does not answer, or polkit does not allow it.
    pub fn open() -> Result<Hypervisor> {
        let machines = Machines::manage()?;
        Ok(Hypervisor { machines })
    }

    /// Every machine, by name. One that cannot be read is left out and logged.
    ///
    /// # Errors
    /// When what runs them does not answer.
    pub fn machines(&self) -> Result<impl Iterator<Item = Machine>> {
        // One odd machine made by hand should not empty the desktop's list.
        let mut machines: Vec<Machine> = self
            .machines
            .listed()?
            .iter()
            .filter_map(|(definition, running)| {
                let state = if *running { State::Running } else { State::Off };
                Machine::from_xml(definition, state)
                    .inspect_err(|error| tracing::warn!(%error, "skipping a machine"))
                    .ok()
            })
            .map(|machine| self.look_closer(machine))
            .collect();
        machines.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(machines.into_iter())
    }

    /// The machine called `name`.
    ///
    /// # Errors
    /// When there is no such machine, or the machines cannot be listed.
    pub fn machine(&self, name: &str) -> Result<Machine> {
        self.machines()?
            .find(|machine| machine.name == name)
            .ok_or_else(|| Error::NoMachine(name.into()))
    }

    /// The running machine at vsock address `cid`, if any, and none if two
    /// claim to have it.
    ///
    /// # Errors
    /// When what runs the machines does not answer.
    pub fn machine_at(&self, cid: u32) -> Result<Option<Machine>> {
        // The address comes from the kernel's vhost-vsock, which stamps every
        // connection with the one the sending machine was given; the guest has
        // no say in it. So the answer lets the desktop label its windows.
        let here = |machine: &Machine| machine.cid == Some(cid) && machine.state.is_active();
        let mut there = self.machines()?.filter(here);
        // One address is one machine's; with two claims to it, nobody knows.
        Ok(there.next().filter(|_| there.next().is_none()))
    }

    /// Starts the machine. Starting one that runs already does nothing.
    ///
    /// # Errors
    /// When there is no such machine or it cannot be started.
    pub fn start(&self, name: &str) -> Result<()> {
        Ok(self.machines.start(name)?)
    }

    /// Asks the machine to shut down, as a power button does, without waiting. The
    /// guest may take its time or refuse; [`Hypervisor::force_off`] does not ask.
    ///
    /// # Errors
    /// When there is no such machine or it cannot be asked.
    pub fn shut_down(&self, name: &str) -> Result<()> {
        if !self.machine(name)?.state.is_active() {
            return Ok(());
        }
        Ok(self.machines.shut_down(name)?)
    }

    /// Stops the machine at once, as pulling its plug would. What it had
    /// not written to its disk is lost.
    ///
    /// # Errors
    /// When there is no such machine or it cannot be stopped.
    pub fn force_off(&self, name: &str) -> Result<()> {
        if !self.machine(name)?.state.is_active() {
            return Ok(());
        }
        Ok(self.machines.stop_now(name)?)
    }

    /// The program that shows the machine's screen, and its arguments. The
    /// screen is this account's to open until the machine is off.
    ///
    /// # Errors
    /// When it does not run, has no screen, or polkit does not allow it.
    pub fn viewer(&self, name: &str) -> Result<Vec<String>> {
        let command = match self.machines.screen(name)? {
            Some(socket) => vec![
                "remote-viewer".into(),
                format!("--title={name}"),
                "--".into(),
                format!("spice+unix://{socket}"),
            ],
            // libvirt's own, until none of a person's machines is left there.
            None => ["virt-viewer", "--connect", "qemu:///system", "--attach"]
                .into_iter()
                .chain(["--reconnect", "--", name])
                .map(str::to_owned)
                .collect(),
        };
        Ok(command)
    }

    /// What a running machine's definition does not say of it: whether it is
    /// paused, and whether its guest agent is there.
    fn look_closer(&self, mut machine: Machine) -> Machine {
        if !machine.state.is_active() {
            return machine;
        }
        // One that has ended meanwhile is gone from the next look.
        if let Ok(Some((state, agent))) = self.machines.status(&machine.name) {
            machine.state = State::of_running(&state);
            if agent && machine.agent == Agent::Silent {
                machine.agent = Agent::Connected;
            }
        }
        machine
    }
}

impl From<Failure> for Error {
    fn from(error: Failure) -> Self {
        match error {
            Failure::NoMachine(name) => Error::NoMachine(name),
            error => Error::Hypervisor(error.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Against the machines of the computer running the tests, which CI does
    /// not have. `cargo test -p derisk-machines -- --ignored`.
    #[test]
    #[ignore = "needs LosOS"]
    fn lists_machines() {
        let hypervisor = Hypervisor::open_read_only().unwrap();
        for machine in hypervisor.machines().unwrap() {
            assert_eq!(
                hypervisor.machine(&machine.name).unwrap().uuid,
                machine.uuid
            );
        }
        assert!(matches!(
            hypervisor.machine("no-such-machine"),
            Err(Error::NoMachine(_))
        ));
    }
}
