//! The gate: guests' connections in, each handed to its machine's waypipe
//! client.

use std::{
    io,
    os::unix::net::UnixStream,
    path::Path,
    time::{Duration, Instant},
};

use vsock::{VMADDR_CID_ANY, VsockListener};

use super::{Sockets, has_display, splice::splice};
use crate::{DISPLAY_PORT, Hypervisor};

/// How long the gate waits for a machine's waypipe client to listen. The
/// desktop starts one as soon as it sees the machine running, which is
/// before the guest has booted far enough to open a window; this covers a
/// desktop that saw it late.
const CLIENT_WAIT: Duration = Duration::from_secs(5);

/// Accepts guests' windows on vsock port [`DISPLAY_PORT`] and hands each
/// connection to its machine's waypipe client, for as long as the session
/// runs.
///
/// Returns only when the port cannot be listened on: without vhost-vsock
/// (`modprobe vhost_vsock`), or when another session holds it.
pub fn gate(sockets: &Sockets, hypervisor: &Hypervisor) -> io::Result<()> {
    let listener = VsockListener::bind_with_cid_port(VMADDR_CID_ANY, DISPLAY_PORT)?;
    std::thread::scope(|scope| {
        for accepted in listener.incoming() {
            let stream = match accepted {
                Ok(stream) => stream,
                Err(error) => {
                    tracing::warn!(%error, "cannot accept a guest's connection");
                    continue;
                }
            };
            let cid = match stream.peer_addr() {
                Ok(address) => address.cid(),
                Err(error) => {
                    tracing::warn!(%error, "a guest's connection has no address");
                    continue;
                }
            };
            let machine = match hypervisor.machine_at(cid) {
                Ok(Some(machine)) if has_display(&machine) => machine,
                Ok(_) => {
                    tracing::warn!(cid, "no running machine has this address; refused");
                    continue;
                }
                Err(error) => {
                    tracing::warn!(%error, cid, "cannot ask libvirt whose address this is");
                    continue;
                }
            };
            let client = sockets.waypipe(&machine.name);
            scope.spawn(move || {
                let routed = connect_when_ready(&client, CLIENT_WAIT)
                    .and_then(|desktop| splice(stream, desktop));
                if let Err(error) = routed {
                    tracing::warn!(%error, machine = machine.name, "a window's connection ended");
                }
            });
        }
    });
    Ok(())
}

/// Connects to the Unix socket at `path`, trying again until it listens or
/// `wait` has passed.
fn connect_when_ready(path: &Path, wait: Duration) -> io::Result<UnixStream> {
    let deadline = Instant::now() + wait;
    loop {
        match UnixStream::connect(path) {
            Ok(stream) => return Ok(stream),
            Err(error) if Instant::now() >= deadline => {
                return Err(io::Error::new(
                    error.kind(),
                    format!("{}: {error}", path.display()),
                ));
            }
            Err(_) => std::thread::sleep(Duration::from_millis(100)),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixListener;

    use super::*;

    #[test]
    fn waits_for_the_client_to_listen() {
        let dir = std::env::temp_dir().join(format!("derisk-gate-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let sockets = Sockets::new(&dir);
        sockets.create().unwrap();
        let path = sockets.waypipe("work");
        assert!(connect_when_ready(&path, Duration::from_millis(200)).is_err());
        std::thread::scope(|scope| {
            scope.spawn(|| {
                std::thread::sleep(Duration::from_millis(300));
                let listener = UnixListener::bind(&path).unwrap();
                drop(listener.accept().unwrap());
            });
            assert!(connect_when_ready(&path, Duration::from_secs(5)).is_ok());
        });
        std::fs::remove_dir_all(dir).unwrap();
    }
}
