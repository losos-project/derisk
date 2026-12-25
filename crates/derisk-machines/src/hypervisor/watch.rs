//! Telling a listener what changes among the machines.

use std::time::Duration;

use crossbeam_channel::{Receiver, Sender, select};

use super::Hypervisor;
use crate::{Machine, Result};

/// Sends the machines on `changes`, at once and whenever a look every `every` finds
/// them changed, until `stop` receives or closes or nobody listens. It blocks.
///
/// # Errors
/// When libvirt does not answer.
pub fn watch(
    hypervisor: &Hypervisor,
    every: Duration,
    changes: &Sender<Vec<Machine>>,
    stop: &Receiver<()>,
) -> Result<()> {
    // libvirt can push lifecycle events instead, but only into an event loop this
    // process would have to run for it; a look every second or two costs one
    // round trip on a local socket.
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
