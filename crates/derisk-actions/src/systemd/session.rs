//! The session's own life: its target, its environment and ending it.

use std::io;

use serde::{Deserialize, Serialize};

/// The session target started once the compositor is ready.
pub const SESSION_TARGET: &str = "derisk-session.target";

/// Where `derisk display-manager` listens for a session asking it to show
/// the login screen, so someone else can log in while it keeps running.
pub const SWITCH_USER_SOCKET: &str = "/run/derisk-dm/switch.sock";

/// Asks `derisk display-manager` to show the login screen on a VT of its own.
/// Connecting is the request; it is heard only from the session on the screen.
///
/// # Errors
/// When nothing listens on [`SWITCH_USER_SOCKET`].
pub fn request_switch_user() -> io::Result<()> {
    std::os::unix::net::UnixStream::connect(SWITCH_USER_SOCKET).map(drop)
}

/// A logind / service-manager session operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionOp {
    /// Lock the session.
    Lock,
    /// Lock the session and show the login screen on another VT, leaving
    /// it running for its owner to come back to.
    SwitchUser,
    /// Suspend to RAM.
    Suspend,
    /// Hibernate.
    Hibernate,
    /// End the session.
    Logout,
    /// Reboot.
    Reboot,
    /// Power off.
    PowerOff,
}

impl SessionOp {
    /// Whether the operation loses unsaved work and needs explicit confirmation.
    #[must_use]
    pub fn is_destructive(self) -> bool {
        matches!(self, Self::Logout | Self::Reboot | Self::PowerOff)
    }
}

/// Command line for a session operation.
pub fn session_argv(op: SessionOp, session_id: Option<&str>) -> Vec<String> {
    let args: Vec<&str> = match op {
        SessionOp::Lock | SessionOp::SwitchUser => match session_id {
            Some(id) => vec!["loginctl", "lock-session", id],
            None => vec!["loginctl", "lock-sessions"],
        },
        SessionOp::Suspend => vec!["systemctl", "suspend"],
        SessionOp::Hibernate => vec!["systemctl", "hibernate"],
        SessionOp::Reboot => vec!["systemctl", "reboot"],
        SessionOp::PowerOff => vec!["systemctl", "poweroff"],
        SessionOp::Logout => match session_id {
            Some(id) => vec!["loginctl", "terminate-session", id],
            None => vec!["systemctl", "--user", "stop", SESSION_TARGET],
        },
    };
    args.into_iter().map(str::to_owned).collect()
}

/// Commands to run once the compositor's Wayland socket is up.
///
/// Exports the session environment to the user manager and D-Bus activation
/// environment, then starts [`SESSION_TARGET`] (which binds
/// `graphical-session.target`), so portals, tray hosts and autostart units see
/// the right display.
pub fn session_start_argv(wayland_display: &str) -> impl Iterator<Item = Vec<String>> + use<> {
    let environment = [
        format!("WAYLAND_DISPLAY={wayland_display}"),
        "XDG_CURRENT_DESKTOP=derisk".to_owned(),
        "XDG_SESSION_TYPE=wayland".to_owned(),
        "XDG_SESSION_DESKTOP=derisk".to_owned(),
        "DISPLAY=".to_owned(),
    ];
    let mut systemd_environment = ["systemctl", "--user", "set-environment"]
        .map(str::to_owned)
        .to_vec();
    systemd_environment.extend(environment.iter().cloned());
    let mut dbus_environment = ["dbus-update-activation-environment", "--systemd"]
        .map(str::to_owned)
        .to_vec();
    dbus_environment.extend(environment);
    [
        systemd_environment,
        dbus_environment,
        ["systemctl", "--user", "--no-block", "start", SESSION_TARGET]
            .map(str::to_owned)
            .to_vec(),
    ]
    .into_iter()
}

/// `systemctl` arguments that stop the headless agent, so the desktop can
/// serve the agent socket on the same path.
pub fn stop_headless_agent_argv() -> Vec<String> {
    [
        "systemctl",
        "--user",
        "stop",
        "derisk-agent.socket",
        "derisk-agent.service",
    ]
    .map(str::to_owned)
    .to_vec()
}

/// The logind session this process runs in, from `XDG_SESSION_ID`.
///
/// Session operations name it, so Lock and Log out act on this session and
/// not on every session of the user.
#[must_use]
pub fn session_id() -> Option<String> {
    std::env::var("XDG_SESSION_ID")
        .ok()
        .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric()))
}
