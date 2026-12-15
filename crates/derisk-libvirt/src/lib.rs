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

mod transient;
mod xdr;

use std::{
    fmt,
    io::{self, Read, Write},
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    sync::Mutex,
};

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

// remote_protocol.x: `REMOTE_PROGRAM`, `REMOTE_PROTOCOL_VERSION`; and
// qemu_protocol.x: `QEMU_PROGRAM`, `QEMU_PROTOCOL_VERSION`.
const REMOTE_PROGRAM: u32 = 0x2000_8086;
const QEMU_PROGRAM: u32 = 0x2000_8087;
const VERSION: u32 = 1;

// `enum remote_procedure`, and `enum qemu_procedure` for the last.
const PROC_CONNECT_OPEN: i32 = 1;
const PROC_DOMAIN_CREATE: i32 = 9;
const PROC_DOMAIN_DESTROY: i32 = 12;
const PROC_DOMAIN_GET_XML_DESC: i32 = 14;
const PROC_DOMAIN_LOOKUP_BY_NAME: i32 = 23;
const PROC_DOMAIN_SHUTDOWN: i32 = 33;
const PROC_AUTH_LIST: i32 = 66;
const PROC_AUTH_POLKIT: i32 = 70;
const PROC_DOMAIN_IS_ACTIVE: i32 = 150;
const PROC_DOMAIN_GET_STATE: i32 = 212;
const PROC_CONNECT_LIST_ALL_DOMAINS: i32 = 273;
const PROC_QEMU_DOMAIN_AGENT_COMMAND: i32 = 3;

// `enum virNetMessageType` and `enum virNetMessageStatus`.
const NET_CALL: u32 = 0;
const NET_REPLY: u32 = 1;
const STATUS_OK: u32 = 0;
const STATUS_ERROR: u32 = 1;

// `enum remote_auth_type`.
const AUTH_NONE: u32 = 0;
const AUTH_POLKIT: u32 = 2;

/// `VIR_CONNECT_RO`.
const CONNECT_RO: u32 = 1;
/// `REMOTE_DOMAIN_LIST_MAX`, `REMOTE_AUTH_TYPE_LIST_MAX`.
const DOMAIN_LIST_MAX: u32 = 16384;
const AUTH_TYPE_LIST_MAX: u32 = 20;
/// The header's six words, and `VIR_NET_MESSAGE_MAX`, the most a message
/// may hold, which bounds what a confused peer can make this allocate.
const HEADER_LEN: usize = 24;
const MESSAGE_MAX: usize = 33_554_432;

pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Why a call failed.
#[derive(Debug)]
pub enum Error {
    /// The socket: no daemon, no permission, or it went away.
    Io(io::Error),
    /// The daemon said something this does not understand.
    Protocol(String),
    /// The daemon wants authentication this cannot give.
    Auth(String),
    /// libvirt reported an error: a `virErrorNumber` and its message.
    Libvirt { code: i32, message: String },
}

impl Error {
    /// libvirt's error number, for an error libvirt reported. [`code`] names
    /// the ones worth telling apart.
    pub fn code(&self) -> Option<i32> {
        match self {
            Error::Libvirt { code, .. } => Some(*code),
            _ => None,
        }
    }

    /// The message alone, as `virErrorPtr->message` has it.
    pub fn message(&self) -> String {
        match self {
            Error::Libvirt { message, .. } => message.clone(),
            other => other.to_string(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(error) => write!(f, "cannot reach libvirt: {error}"),
            Error::Protocol(what) => write!(f, "libvirt's reply is not understood: {what}"),
            Error::Auth(what) => write!(f, "libvirt wants authentication: {what}"),
            Error::Libvirt { message, .. } => f.write_str(message),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Error {
        Error::Io(error)
    }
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

struct Stream {
    socket: UnixStream,
    serial: u32,
    /// Set when a call died halfway, so the next one fails at once instead
    /// of reading the rest of the last one's reply as its own.
    broken: bool,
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

    /// `virConnectListAllDomains` with no flags: every machine libvirt keeps
    /// a definition of, and any it runs without one.
    pub fn list_all_domains(&self) -> Result<Vec<Domain>> {
        // remote_connect_list_all_domains_args { int need_results;
        // unsigned int flags; }
        let mut args = Encoder::default();
        args.i32(1).u32(0);
        let reply = self.call(REMOTE_PROGRAM, PROC_CONNECT_LIST_ALL_DOMAINS, args)?;
        // ..._ret { remote_nonnull_domain domains<>; unsigned int ret; }
        let mut reply = Decoder::new(&reply);
        (0..reply.count(DOMAIN_LIST_MAX)?)
            .map(|_| Domain::decode(&mut reply))
            .collect()
    }

    /// `virDomainLookupByName`.
    pub fn lookup_domain_by_name(&self, name: &str) -> Result<Domain> {
        // remote_domain_lookup_by_name_args { remote_nonnull_string name; }
        let mut args = Encoder::default();
        args.string(name);
        let reply = self.call(REMOTE_PROGRAM, PROC_DOMAIN_LOOKUP_BY_NAME, args)?;
        // ..._ret { remote_nonnull_domain dom; }
        Domain::decode(&mut Decoder::new(&reply))
    }

    /// `virDomainGetState`: the state, a `virDomainState`, and why.
    pub fn domain_state(&self, domain: &Domain) -> Result<(u32, u32)> {
        // remote_domain_get_state_args { dom; unsigned int flags; }
        let mut args = Encoder::default();
        domain.encode(&mut args);
        args.u32(0);
        let reply = self.call(REMOTE_PROGRAM, PROC_DOMAIN_GET_STATE, args)?;
        // ..._ret { int state; int reason; }
        let mut reply = Decoder::new(&reply);
        Ok((reply.u32()?, reply.u32()?))
    }

    /// `virDomainGetXMLDesc` with no flags: the live definition.
    pub fn domain_xml(&self, domain: &Domain) -> Result<String> {
        // remote_domain_get_xml_desc_args { dom; unsigned int flags; }
        let mut args = Encoder::default();
        domain.encode(&mut args);
        args.u32(0);
        let reply = self.call(REMOTE_PROGRAM, PROC_DOMAIN_GET_XML_DESC, args)?;
        // ..._ret { remote_nonnull_string xml; }
        Decoder::new(&reply).string()
    }

    /// `virDomainIsActive`.
    pub fn domain_is_active(&self, domain: &Domain) -> Result<bool> {
        // remote_domain_is_active_ret { int active; }
        let reply = self.call(
            REMOTE_PROGRAM,
            PROC_DOMAIN_IS_ACTIVE,
            self.domain_args(domain),
        )?;
        Ok(Decoder::new(&reply).i32()? != 0)
    }

    /// `virDomainCreate`: starts the machine.
    pub fn domain_create(&self, domain: &Domain) -> Result<()> {
        self.call(REMOTE_PROGRAM, PROC_DOMAIN_CREATE, self.domain_args(domain))
            .map(drop)
    }

    /// `virDomainShutdown`: presses the machine's power button.
    pub fn domain_shutdown(&self, domain: &Domain) -> Result<()> {
        self.call(
            REMOTE_PROGRAM,
            PROC_DOMAIN_SHUTDOWN,
            self.domain_args(domain),
        )
        .map(drop)
    }

    /// `virDomainDestroy`: pulls its plug.
    pub fn domain_destroy(&self, domain: &Domain) -> Result<()> {
        self.call(
            REMOTE_PROGRAM,
            PROC_DOMAIN_DESTROY,
            self.domain_args(domain),
        )
        .map(drop)
    }

    /// `virDomainQemuAgentCommand`: sends `command`, a QMP-style JSON
    /// object, to the machine's guest agent and waits up to `timeout`
    /// seconds for what it answers.
    pub fn qemu_agent_command(
        &self,
        domain: &Domain,
        command: &str,
        timeout: i32,
    ) -> Result<Option<String>> {
        // qemu_domain_agent_command_args { dom; remote_nonnull_string cmd;
        // int timeout; unsigned int flags; }
        let mut args = Encoder::default();
        domain.encode(&mut args);
        args.string(command).i32(timeout).u32(0);
        let reply = self.call(QEMU_PROGRAM, PROC_QEMU_DOMAIN_AGENT_COMMAND, args)?;
        // qemu_domain_agent_command_ret { remote_string result; }
        Decoder::new(&reply).optional_string()
    }

    /// The body of the calls that take only a machine.
    fn domain_args(&self, domain: &Domain) -> Encoder {
        let mut args = Encoder::default();
        domain.encode(&mut args);
        args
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

impl Stream {
    fn call(&mut self, program: u32, procedure: i32, body: &[u8]) -> Result<Vec<u8>> {
        self.serial = self.serial.wrapping_add(1);
        let serial = self.serial;

        let mut message = Encoder::default();
        message
            .u32(u32::try_from(4 + HEADER_LEN + body.len()).map_err(too_long)?)
            .u32(program)
            .u32(VERSION)
            .i32(procedure)
            .u32(NET_CALL)
            .u32(serial)
            .u32(STATUS_OK);
        let mut message = message.finish();
        if message.len() - 4 + body.len() > MESSAGE_MAX {
            return Err(too_long(()));
        }
        message.extend_from_slice(body);
        self.socket.write_all(&message)?;

        loop {
            let packet = self.read_packet()?;
            let mut header = Decoder::new(&packet);
            let (prog, vers, proc, kind, reply_serial, status) = (
                header.u32()?,
                header.u32()?,
                header.i32()?,
                header.u32()?,
                header.u32()?,
                header.u32()?,
            );
            // Anything that is not the reply to this call, such as a
            // keepalive or an event nobody asked for, is not for it.
            if kind != NET_REPLY || reply_serial != serial || prog != program || proc != procedure {
                continue;
            }
            if vers != VERSION {
                return Err(Error::Protocol(format!("protocol version {vers}")));
            }
            return match status {
                STATUS_OK => Ok(header.rest().to_vec()),
                STATUS_ERROR => Err(libvirt_error(&mut header)),
                other => Err(Error::Protocol(format!("reply status {other}"))),
            };
        }
    }

    /// The next message, without its length word.
    fn read_packet(&mut self) -> Result<Vec<u8>> {
        let mut length = [0; 4];
        self.socket.read_exact(&mut length)?;
        let length = u32::from_be_bytes(length) as usize;
        // The length counts its own word.
        if !(4 + HEADER_LEN..=4 + MESSAGE_MAX).contains(&length) {
            return Err(Error::Protocol(format!("a message of {length} bytes")));
        }
        let mut packet = vec![0; length - 4];
        self.socket.read_exact(&mut packet)?;
        Ok(packet)
    }
}

fn too_long<E>(_: E) -> Error {
    Error::Protocol("a call larger than libvirt takes".into())
}

/// `remote_error`: code, domain, message, level, and four more fields that
/// only say which object the error is about.
fn libvirt_error(body: &mut Decoder) -> Error {
    let read = |body: &mut Decoder| -> Result<(i32, String)> {
        let code = body.i32()?;
        let _domain = body.i32()?;
        let message = body.optional_string()?;
        Ok((code, message.unwrap_or_default()))
    };
    match read(body) {
        Ok((code, message)) => Error::Libvirt { code, message },
        Err(error) => error,
    }
}

#[cfg(test)]
mod tests;
