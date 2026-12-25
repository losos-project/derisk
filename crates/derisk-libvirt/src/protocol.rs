//! The numbers of libvirt's protocol, as its `.x` files name them.

// remote_protocol.x: `REMOTE_PROGRAM`, `REMOTE_PROTOCOL_VERSION`; and
// qemu_protocol.x: `QEMU_PROGRAM`, `QEMU_PROTOCOL_VERSION`.
pub(crate) const REMOTE_PROGRAM: u32 = 0x2000_8086;
pub(crate) const QEMU_PROGRAM: u32 = 0x2000_8087;
pub(crate) const VERSION: u32 = 1;

// `enum remote_procedure`, and `enum qemu_procedure` for the last.
pub(crate) const PROC_CONNECT_OPEN: i32 = 1;
pub(crate) const PROC_DOMAIN_CREATE: i32 = 9;
pub(crate) const PROC_DOMAIN_DESTROY: i32 = 12;
pub(crate) const PROC_DOMAIN_GET_XML_DESC: i32 = 14;
pub(crate) const PROC_DOMAIN_LOOKUP_BY_NAME: i32 = 23;
pub(crate) const PROC_DOMAIN_SHUTDOWN: i32 = 33;
pub(crate) const PROC_AUTH_LIST: i32 = 66;
pub(crate) const PROC_AUTH_POLKIT: i32 = 70;
pub(crate) const PROC_DOMAIN_IS_ACTIVE: i32 = 150;
pub(crate) const PROC_DOMAIN_GET_STATE: i32 = 212;
pub(crate) const PROC_CONNECT_LIST_ALL_DOMAINS: i32 = 273;
pub(crate) const PROC_QEMU_DOMAIN_AGENT_COMMAND: i32 = 3;

// `enum virNetMessageType` and `enum virNetMessageStatus`.
pub(crate) const NET_CALL: u32 = 0;
pub(crate) const NET_REPLY: u32 = 1;
pub(crate) const STATUS_OK: u32 = 0;
pub(crate) const STATUS_ERROR: u32 = 1;

// `enum remote_auth_type`.
pub(crate) const AUTH_NONE: u32 = 0;
pub(crate) const AUTH_POLKIT: u32 = 2;

/// `VIR_CONNECT_RO`.
pub(crate) const CONNECT_RO: u32 = 1;
/// `REMOTE_DOMAIN_LIST_MAX`, `REMOTE_AUTH_TYPE_LIST_MAX`.
pub(crate) const DOMAIN_LIST_MAX: u32 = 16384;
pub(crate) const AUTH_TYPE_LIST_MAX: u32 = 20;
/// The header's six words, and `VIR_NET_MESSAGE_MAX`, the most a message
/// may hold, which bounds what a confused peer can make this allocate.
pub(crate) const HEADER_LEN: usize = 24;
pub(crate) const MESSAGE_MAX: usize = 33_554_432;
