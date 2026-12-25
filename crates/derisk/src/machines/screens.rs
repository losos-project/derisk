//! A machine's own screen in a window, through virt-viewer.

use std::process::Stdio;

use derisk_machines::display;
use tracing::{info, warn};

use super::MachineDisplays;

/// The URI virt-viewer reaches pm's machines at.
const LIBVIRT_URI: &str = "qemu:///system";

impl MachineDisplays {
    /// Opens a virt-viewer on the screen of each running machine that has
    /// one, its socket open and its screen not hidden, and notes which
    /// viewers were closed.
    ///
    /// virt-viewer is a client of the machine's own socket, not the
    /// session's, so its window is framed in the machine's colour like the
    /// machine's apps' windows are, and whatever the compositor holds back
    /// from an untrusted machine it holds back from its screen too.
    pub(super) fn show_screens(&mut self) {
        let mut closed = Vec::new();
        self.viewers.retain(|name, child| match child.try_wait() {
            Ok(None) => true,
            _ => {
                closed.push(name.clone());
                false
            }
        });
        for name in closed {
            info!(machine = name, "machine's screen closed");
            self.hidden.insert(name);
        }
        let screens: Vec<String> = self
            .machines
            .iter()
            .filter(|m| m.screen && m.state.is_active() && display::has_display(m))
            .map(|m| m.name.clone())
            .collect();
        for name in &screens {
            let socket = self.sockets.wayland(name);
            if self.viewers.contains_key(name)
                || self.hidden.contains(name)
                || !self.clients.contains_key(name)
                || !socket.exists()
            {
                continue;
            }
            match viewer(name, &socket).spawn() {
                Ok(child) => {
                    info!(machine = name, "showing the machine's screen");
                    self.viewers.insert(name.clone(), child);
                }
                Err(e) => {
                    warn!(machine = name, error = %e, "cannot start virt-viewer");
                    self.hidden.insert(name.clone());
                }
            }
        }
    }
}

/// virt-viewer on `machine`'s screen, a client of `socket`.
fn viewer(machine: &str, socket: &std::path::Path) -> std::process::Command {
    let mut command = std::process::Command::new("virt-viewer");
    command
        .args(["--connect", LIBVIRT_URI, "--attach", "--reconnect", "--"])
        .arg(machine)
        // An absolute WAYLAND_DISPLAY is used as the socket's path, and GTK
        // would take an X display over it if it had one.
        .env("WAYLAND_DISPLAY", socket)
        .env("GDK_BACKEND", "wayland")
        .env_remove("WAYLAND_SOCKET")
        .env_remove("DISPLAY")
        .stdin(Stdio::null());
    command
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, ffi::OsStr};

    use super::*;

    #[test]
    fn a_screen_is_shown_on_its_machines_socket_and_nowhere_else() {
        let socket = std::path::Path::new("/run/user/1000/derisk/machines/win.wayland");
        let command = viewer("win", socket);
        assert_eq!(command.get_program(), "virt-viewer");
        let args: Vec<_> = command.get_args().collect();
        assert_eq!(
            args,
            [
                "--connect",
                LIBVIRT_URI,
                "--attach",
                "--reconnect",
                "--",
                "win"
            ]
        );
        let env: HashMap<&OsStr, Option<&OsStr>> = command.get_envs().collect();
        assert_eq!(env[OsStr::new("WAYLAND_DISPLAY")], Some(socket.as_os_str()));
        assert_eq!(env[OsStr::new("GDK_BACKEND")], Some(OsStr::new("wayland")));
        assert_eq!(env[OsStr::new("DISPLAY")], None);
    }
}
