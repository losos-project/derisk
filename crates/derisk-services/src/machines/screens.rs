//! A machine's own screen in a window, through virt-viewer.

use std::{process::Stdio, time::Instant};

use derisk_machines::display;
use tracing::{info, warn};

use super::{MachineDisplays, orders::Order};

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
        self.viewers.retain(|name, child| {
            if let Ok(None) = child.try_wait() {
                true
            } else {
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
            // Nobody asked for this screen yet, so polkit is asked first
            // whether showing it would put up a password dialog.
            if !self.shown.contains(name) {
                if self.orders.try_send(Order::Screen(name.clone())).is_ok() {
                    self.hidden.insert(name.clone());
                }
                continue;
            }
            match viewer(name, &socket).spawn() {
                Ok(child) => {
                    info!(machine = name, "showing the machine's screen");
                    self.openings.screen(name, Instant::now());
                    self.viewers.insert(name.clone(), child);
                }
                Err(e) => {
                    warn!(machine = name, error = %e, "cannot start virt-viewer");
                    self.hidden.insert(name.clone());
                }
            }
        }
    }

    /// Lets `machine`'s screen be shown, by the next poll.
    pub(super) fn show(&mut self, machine: String) {
        self.hidden.remove(&machine);
        self.shown.insert(machine);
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
    use std::{
        collections::{HashMap, HashSet},
        ffi::OsStr,
    };

    use crossbeam_channel::bounded;
    use derisk_machines::{Label, Machine, State, display::Sockets};

    use super::*;
    use crate::machines::{
        opening::{Heard, Openings},
        orders::ORDERS,
    };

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

    #[test]
    fn a_screen_waits_for_polkits_answer_before_a_viewer_opens_on_it() {
        let runtime = std::env::temp_dir().join(format!("derisk-screen-{}", std::process::id()));
        let sockets = Sockets::new(&runtime);
        sockets.create().unwrap();
        std::fs::write(sockets.wayland("win"), "").unwrap();
        let (_changes, changes) = bounded(1);
        let (stop, _) = bounded(0);
        let (orders, asked) = bounded(ORDERS);
        let (_heard, heard) = bounded(1);
        let mut displays = MachineDisplays {
            sockets,
            changes,
            _stop: stop,
            orders,
            opened: HashMap::new(),
            openings: Openings::default(),
            heard,
            machines: vec![Machine {
                name: "win".into(),
                label: Label::Blue,
                state: State::Running,
                screen: true,
                cid: Some(3),
                ..Machine::default()
            }],
            apps: HashMap::new(),
            answered: HashMap::new(),
            asked: HashMap::new(),
            cache: None,
            clients: HashMap::new(),
            failed: HashSet::new(),
            viewers: HashMap::new(),
            hidden: HashSet::new(),
            shown: HashSet::new(),
        };
        let client = std::process::Command::new("true").spawn().unwrap();
        displays.clients.insert("win".into(), client);
        displays.show_screens();
        displays.show_screens();
        assert!(displays.viewers.is_empty());
        let sent: Vec<Order> = asked.try_iter().collect();
        assert!(matches!(&sent[..], [Order::Screen(name)] if name == "win"));
        // Without an answer it stays hidden; polkit's yes brings it out.
        assert!(displays.hidden.contains("win"));
        displays.hear(Heard::Show("win".into()));
        assert!(displays.shown.contains("win") && !displays.hidden.contains("win"));
        drop(displays);
        let _ = std::fs::remove_dir_all(&runtime);
    }
}
