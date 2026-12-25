//! The calls derisk makes of libvirt, spoken in libvirt's own RPC protocol
//! instead of through its C library.
//!
//! libvirtd listens on a unix socket (`/run/libvirt/libvirt-sock`, and
//! `-ro` beside it for a connection that can only look). A message is its
//! length, a six-word header (program, version, procedure, type, serial,
//! status) and an XDR body, and every call here is one message out and one
//! back. The numbers and the bodies are the ones in libvirt's
//! `src/remote/remote_protocol.x` and `qemu_protocol.x`; each is named where
//! it is used.
//!
//! Nothing links `libvirt.so`. That is the point: an image that builds
//! derisk against the C library carries libvirt, and with it, on x86_64,
//! libvirt's Xen driver and everything that pulls in.

mod calls;
mod error;
mod protocol;
mod stream;
mod transient;
mod xdr;

use std::{
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    sync::Mutex,
};

pub use error::{Error, Result};
use protocol::{
    AUTH_NONE, AUTH_POLKIT, AUTH_TYPE_LIST_MAX, CONNECT_RO, PROC_AUTH_LIST, PROC_AUTH_POLKIT,
    PROC_CONNECT_OPEN, REMOTE_PROGRAM,
};
use stream::Stream;
pub use transient::Start;
use xdr::{Decoder, Encoder};

/// The URI of libvirt's system daemon, which is the only one this speaks to.
pub const SYSTEM_URI: &str = "qemu:///system";

/// Error codes of libvirt's `virErrorNumber`, the ones a caller tells apart.
pub mod code {
    /// `VIR_ERR_NO_DOMAIN`: no machine of that name.
    pub const NO_DOMAIN: i32 = 42;
    /// `VIR_ERR_OPERATION_INVALID`: not applicable now, such as a guest
    /// agent call to a machine that is not running.
    pub const OPERATION_INVALID: i32 = 55;
    /// `VIR_ERR_AGENT_UNRESPONSIVE`: the guest agent did not answer.
    pub const AGENT_UNRESPONSIVE: i32 = 86;
}

/// A machine, as libvirt names it: `remote_nonnull_domain`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Domain {
    pub name: String,
    pub uuid: [u8; 16],
    /// The running machine's id, and -1 for one that is not running.
    pub id: i32,
}

impl Domain {
    fn encode(&self, to: &mut Encoder) {
        to.string(&self.name).fixed(&self.uuid).i32(self.id);
    }

    fn decode(from: &mut Decoder) -> Result<Domain> {
        Ok(Domain {
            name: from.string()?,
            uuid: from.fixed()?,
            id: from.i32()?,
        })
    }
}

/// A connection to libvirt's system daemon. Calls on one connection take
/// turns; open another to make them side by side.
pub struct Connection {
    stream: Mutex<Stream>,
}

impl Connection {
    /// Opens `qemu:///system`. A read-only connection needs no permission
    /// and can only look; the other can also start, stop and run programs
    /// in machines, which polkit allows administrators (LosOS's rule) and
    /// asks everyone else for.
    pub fn open(read_only: bool) -> Result<Connection> {
        // libvirtd's own sockets, and the modular daemon's if that is what
        // runs: the first is the one that exists on every image here.
        let suffix = if read_only { "-ro" } else { "" };
        let socket = ["libvirt-sock", "virtqemud-sock"]
            .iter()
            .map(|name| PathBuf::from(format!("/run/libvirt/{name}{suffix}")))
            .find(|path| path.exists())
            .unwrap_or_else(|| PathBuf::from(format!("/run/libvirt/libvirt-sock{suffix}")));
        Connection::open_at(&socket, SYSTEM_URI, read_only)
    }

    /// Opens `uri` through the daemon listening on `socket`.
    pub fn open_at(socket: &Path, uri: &str, read_only: bool) -> Result<Connection> {
        let connection = Connection {
            stream: Mutex::new(Stream {
                socket: UnixStream::connect(socket)?,
                serial: 0,
                broken: false,
            }),
        };
        connection.authenticate()?;
        let mut args = Encoder::default();
        args.optional_string(Some(uri))
            .u32(if read_only { CONNECT_RO } else { 0 });
        connection.call(REMOTE_PROGRAM, PROC_CONNECT_OPEN, args)?;
        Ok(connection)
    }

    /// `remoteAuthenticate`: asks what the daemon wants and gives it. A
    /// unix socket wants nothing, or polkit's say-so about this process,
    /// which the daemon reads off the socket and this only has to ask for.
    fn authenticate(&self) -> Result<()> {
        let reply = self.call(REMOTE_PROGRAM, PROC_AUTH_LIST, Encoder::default())?;
        let mut reply = Decoder::new(&reply);
        let mut types = Vec::new();
        for _ in 0..reply.count(AUTH_TYPE_LIST_MAX)? {
            types.push(reply.u32()?);
        }
        if types.is_empty() || types.contains(&AUTH_NONE) {
            return Ok(());
        }
        if types.contains(&AUTH_POLKIT) {
            // remote_auth_polkit_ret { int complete }
            self.call(REMOTE_PROGRAM, PROC_AUTH_POLKIT, Encoder::default())?;
            return Ok(());
        }
        Err(Error::Auth(format!(
            "only types {types:?} are on offer, and none is one this speaks"
        )))
    }

    /// One call: sends it, and returns the body of its reply, or the error
    /// libvirt answered with.
    fn call(&self, program: u32, procedure: i32, args: Encoder) -> Result<Vec<u8>> {
        let mut stream = self
            .stream
            .lock()
            .map_err(|_| Error::Protocol("a call panicked on this connection".into()))?;
        if stream.broken {
            return Err(Error::Protocol(
                "an earlier call on this connection died halfway".into(),
            ));
        }
        let result = stream.call(program, procedure, &args.finish());
        if matches!(result, Err(Error::Io(_) | Error::Protocol(_))) {
            stream.broken = true;
        }
        result
    }
}

#[cfg(test)]
mod tests;
