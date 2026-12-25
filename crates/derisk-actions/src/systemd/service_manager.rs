//! The service manager's protocol: readiness, the watchdog and the sockets
//! it passes on.

use std::{os::unix::net::UnixDatagram, path::Path, time::Duration};

fn notify_socket() -> Option<UnixDatagram> {
    let path = std::env::var_os("NOTIFY_SOCKET")?;
    let socket = UnixDatagram::unbound().ok()?;
    let bytes = path.as_encoded_bytes();
    if let Some(name) = bytes.strip_prefix(b"@") {
        use std::os::linux::net::SocketAddrExt;
        let addr = std::os::unix::net::SocketAddr::from_abstract_name(name).ok()?;
        socket.connect_addr(&addr).ok()?;
    } else {
        socket.connect(Path::new(&path)).ok()?;
    }
    Some(socket)
}

/// Sends an `sd_notify` message (e.g. `READY=1`). Outside systemd it does nothing.
pub fn notify(state: &str) {
    if let Some(socket) = notify_socket() {
        // Nothing here can help a service manager that does not listen.
        let _ = socket.send(state.as_bytes());
    }
}

/// Tells the service manager the shell is ready, with a status line.
pub fn notify_ready(status: &str) {
    notify(&format!("READY=1\nSTATUS={}", status.replace('\n', " ")));
}

/// Updates the status shown by `systemctl status`.
pub fn notify_status(status: &str) {
    notify(&format!("STATUS={}", status.replace('\n', " ")));
}

/// Sends a watchdog keep-alive.
pub fn notify_watchdog() {
    notify("WATCHDOG=1");
}

/// Announces shutdown.
pub fn notify_stopping() {
    notify("STOPPING=1");
}

/// How often to send watchdog keep-alives (half of `WatchdogSec=`), if enabled.
#[must_use]
pub fn watchdog_interval() -> Option<Duration> {
    watchdog_interval_from(
        std::env::var("WATCHDOG_USEC").ok().as_deref(),
        std::env::var("WATCHDOG_PID").ok().as_deref(),
        std::process::id(),
    )
}

/// [`watchdog_interval`] from explicit values.
#[must_use]
pub fn watchdog_interval_from(usec: Option<&str>, pid: Option<&str>, me: u32) -> Option<Duration> {
    if pid.is_some_and(|p| p.parse::<u32>().ok() != Some(me)) {
        return None;
    }
    let usec: u64 = usec?.parse().ok().filter(|u| *u > 0)?;
    Some(Duration::from_micros(usec / 2))
}

/// The first socket-activation file descriptor passed to this process.
///
/// Returns `None` unless `LISTEN_PID` names this process and `LISTEN_FDS`
/// is at least one. The descriptor is always 3 (`SD_LISTEN_FDS_START`).
#[must_use]
pub fn listen_fd() -> Option<i32> {
    listen_fd_from(
        std::env::var("LISTEN_PID").ok().as_deref(),
        std::env::var("LISTEN_FDS").ok().as_deref(),
        std::process::id(),
    )
}

/// [`listen_fd`] from explicit values.
#[must_use]
pub fn listen_fd_from(pid: Option<&str>, fds: Option<&str>, me: u32) -> Option<i32> {
    (pid?.parse::<u32>().ok()? == me && fds?.parse::<u32>().ok()? >= 1).then_some(3)
}
