mod program;

use std::time::Duration;

use crossbeam_channel::{Receiver, Sender, select};
use losos_libvirt::{Connection, Domain, ErrorCode};
use losos_machines::Record;
pub use program::{Exit, Program};

use crate::{Error, Machine, Result, State};

/// A connection to libvirt's system daemon, over its socket
/// ([`losos_libvirt`]: nothing here links libvirt's C library), and the
/// records of the machines that LosOS runs without libvirt.
///
/// [`Hypervisor::open_read_only`] needs no permission at all, which is
/// enough to list machines and find one by its vsock address.
/// [`Hypervisor::open`] can also start and stop them and run programs in
/// them; polkit lets administrators open it (LosOS's rule) and asks
/// everyone else for an administrator's password.
pub struct Hypervisor {
    connection: Connection,
    record: Record,
}

impl Hypervisor {
    /// A connection that can only look.
    pub fn open_read_only() -> Result<Hypervisor> {
        Hypervisor::connect(true)
    }

    /// A connection that can also change things.
    pub fn open() -> Result<Hypervisor> {
        Hypervisor::connect(false)
    }

    fn connect(read_only: bool) -> Result<Hypervisor> {
        Ok(Hypervisor {
            connection: Connection::open(read_only).map_err(libvirt)?,
            record: Record::default(),
        })
    }

    /// Every machine libvirt keeps a definition of, and any it runs without
    /// one, in libvirt's order, then the running ones that have a systemd
    /// unit of their own instead of libvirt.
    ///
    /// A machine whose definition cannot be read is left out and logged:
    /// one odd domain made by hand should not empty the desktop's list.
    pub fn machines(&self) -> Result<impl Iterator<Item = Machine>> {
        let domains = self.connection.list_all_domains().map_err(libvirt)?;
        let recorded = self
            .record
            .definitions()
            .inspect_err(|error| tracing::warn!(%error, "only libvirt's machines are known"))
            .unwrap_or_default();
        Ok(domains
            .iter()
            .map(|domain| self.describe(domain))
            .chain(
                recorded
                    .iter()
                    .map(|definition| Machine::from_xml(definition, State::Running)),
            )
            .filter_map(|machine| {
                machine
                    .inspect_err(|error| tracing::warn!(%error, "skipping a machine"))
                    .ok()
            })
            .collect::<Vec<_>>()
            .into_iter())
    }

    /// The machine called `name`.
    pub fn machine(&self, name: &str) -> Result<Machine> {
        self.describe(&self.domain(name)?)
    }

    /// The running machine at vsock address `cid`, if any, and none if two
    /// claim to have it.
    ///
    /// The address comes from the kernel's vhost-vsock, which stamps every
    /// connection with the address libvirt gave the sending machine; the
    /// guest has no say in it. So the answer is which machine really sent a
    /// connection, which is what lets the desktop label its windows.
    pub fn machine_at(&self, cid: u32) -> Result<Option<Machine>> {
        let here = |machine: &Machine| machine.cid == Some(cid) && machine.state.is_active();
        let mut there = self.machines()?.filter(here);
        // One address is one machine's; with two claims to it, nobody knows.
        Ok(there.next().filter(|_| there.next().is_none()))
    }

    /// Starts the machine. Starting one that runs already does nothing.
    pub fn start(&self, name: &str) -> Result<()> {
        let domain = self.domain(name)?;
        if self.connection.domain_is_active(&domain).map_err(libvirt)? {
            return Ok(());
        }
        self.connection.domain_create(&domain).map_err(libvirt)
    }

    /// Asks the machine to shut down, the way a power button does, and
    /// returns without waiting for it to. The guest may take its time or
    /// refuse; [`Hypervisor::force_off`] does not ask.
    pub fn shut_down(&self, name: &str) -> Result<()> {
        let domain = self.domain(name)?;
        if !self.connection.domain_is_active(&domain).map_err(libvirt)? {
            return Ok(());
        }
        self.connection.domain_shutdown(&domain).map_err(libvirt)
    }

    /// Stops the machine at once, as pulling its plug would. What it had
    /// not written to its disk is lost.
    pub fn force_off(&self, name: &str) -> Result<()> {
        let domain = self.domain(name)?;
        if !self.connection.domain_is_active(&domain).map_err(libvirt)? {
            return Ok(());
        }
        self.connection.domain_destroy(&domain).map_err(libvirt)
    }

    fn describe(&self, domain: &Domain) -> Result<Machine> {
        let (state, _reason) = self.connection.domain_state(domain).map_err(libvirt)?;
        let xml = self.connection.domain_xml(domain).map_err(libvirt)?;
        Machine::from_xml(&xml, State::from_libvirt(state))
    }

    fn domain(&self, name: &str) -> Result<Domain> {
        self.connection
            .lookup_domain_by_name(name)
            .map_err(|error| {
                if error.is(ErrorCode::NoDomain) {
                    Error::NoMachine(name.into())
                } else {
                    libvirt(error)
                }
            })
    }
}

/// Sends the list of machines on `changes` whenever it differs from the
/// last one sent, checking every `every`, until `stop` receives or closes
/// or nobody listens on `changes` any more.
///
/// The first list goes out at once. libvirt can push lifecycle events
/// instead, but only into an event loop this process would have to run for
/// it; a look every second or two costs one round trip on a local socket.
/// Run it on a thread of the caller's: it blocks.
pub fn watch(
    hypervisor: &Hypervisor,
    every: Duration,
    changes: &Sender<Vec<Machine>>,
    stop: &Receiver<()>,
) -> Result<()> {
    let mut last = None;
    loop {
        let machines: Vec<Machine> = hypervisor.machines()?.collect();
        if last.as_ref() != Some(&machines) {
            last = Some(machines.clone());
            select! {
                send(changes, machines) -> sent => if sent.is_err() { return Ok(()) },
                recv(stop) -> _ => return Ok(()),
            }
        }
        select! {
            recv(stop) -> _ => return Ok(()),
            default(every) => {}
        }
    }
}

fn libvirt(error: losos_libvirt::Error) -> Error {
    Error::Libvirt(error.message())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Against the libvirt daemon of the machine running the tests, which
    /// CI does not have. `cargo test -p derisk-machines -- --ignored`.
    #[test]
    #[ignore = "needs libvirtd"]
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
