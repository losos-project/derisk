//! How a machine's windows reach the desktop.
//!
//! In the guest, apps connect to a waypipe server (`waypipe --vsock -s 2:7350
//! server`) as their compositor, and it carries each app's Wayland connection
//! over virtio-vsock to the host (address 2), one stream per app. On the
//! host, three things meet it:
//!
//! 1. [`gate`] accepts on vsock port [`DISPLAY_PORT`]. The kernel stamps each
//!    connection with the address libvirt gave the sending machine, and the
//!    gate asks libvirt which machine has that address now.
//! 2. It hands the connection to that machine's waypipe client, listening on
//!    [`Sockets::waypipe`], which turns waypipe's stream back into Wayland.
//! 3. The waypipe client connects to [`Sockets::wayland`], a socket the
//!    compositor opened for that machine alone and marks every client of
//!    with the [`SANDBOX_ENGINE`] sandbox, the machine's name and its UUID.
//!
//! So a window's machine is known from where its connection came in, never
//! from anything the guest says, and a guest cannot reach another machine's
//! socket: it only ever talks to the gate, and the gate picks the socket.

mod gateway;
mod splice;

use std::{
    io,
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
    process::Command,
};

pub use gateway::gate;

#[cfg(doc)]
use crate::DISPLAY_PORT;
use crate::{Machine, SANDBOX_ENGINE};

/// Where one session keeps its machines' sockets:
/// `$XDG_RUNTIME_DIR/derisk/machines`, which only the session's user can
/// enter.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Sockets {
    dir: PathBuf,
}

impl Sockets {
    /// The sockets under `runtime_dir` (`$XDG_RUNTIME_DIR`).
    #[must_use]
    pub fn new(runtime_dir: &Path) -> Sockets {
        Sockets {
            dir: runtime_dir.join("derisk").join("machines"),
        }
    }

    /// The directory, made if it is missing, readable by its owner alone.
    ///
    /// # Errors
    /// When the directory cannot be made.
    pub fn create(&self) -> io::Result<&Path> {
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&self.dir)?;
        Ok(&self.dir)
    }

    /// The compositor's socket for `machine`'s windows.
    #[must_use]
    pub fn wayland(&self, machine: &str) -> PathBuf {
        self.dir.join(format!("{machine}.wayland"))
    }

    /// Where `machine`'s waypipe client listens for the gate.
    #[must_use]
    pub fn waypipe(&self, machine: &str) -> PathBuf {
        self.dir.join(format!("{machine}.waypipe"))
    }

    /// The waypipe client for `machine`: it listens on
    /// [`Sockets::waypipe`] and connects each stream the gate brings it to
    /// [`Sockets::wayland`], one Wayland connection per app.
    #[must_use]
    pub fn waypipe_client(&self, machine: &str) -> Command {
        let mut command = Command::new("waypipe");
        command
            .arg("--socket")
            .arg(self.waypipe(machine))
            .arg("client")
            // An absolute WAYLAND_DISPLAY is used as the socket's path.
            .env("WAYLAND_DISPLAY", self.wayland(machine))
            // The guest's apps reach no other host program through it.
            .env_remove("WAYLAND_SOCKET")
            .env_remove("DISPLAY");
        command
    }
}

/// Whether `machine` can have sockets: its name is a file name. pm's
/// machines always can; a domain made by hand might be called anything.
#[must_use]
pub fn has_display(machine: &Machine) -> bool {
    let name = machine.name.as_str();
    !name.is_empty() && name != "." && name != ".." && !name.contains('/')
}

/// The `wp_security_context_v1` metadata for `machine`'s socket: sandbox
/// engine, app id and instance id.
#[must_use]
pub fn sandbox(machine: &Machine) -> [String; 3] {
    [
        SANDBOX_ENGINE.to_owned(),
        machine.name.clone(),
        machine.uuid.clone(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Label, State};

    #[test]
    fn sockets_live_under_the_runtime_dir() {
        let sockets = Sockets::new(Path::new("/run/user/1000"));
        assert_eq!(
            sockets.wayland("work"),
            Path::new("/run/user/1000/derisk/machines/work.wayland")
        );
        assert_eq!(
            sockets.waypipe("work"),
            Path::new("/run/user/1000/derisk/machines/work.waypipe")
        );
        let client = sockets.waypipe_client("work");
        let args: Vec<_> = client.get_args().collect();
        assert_eq!(
            args,
            [
                "--socket",
                "/run/user/1000/derisk/machines/work.waypipe",
                "client"
            ]
        );
        assert!(
            client
                .get_envs()
                .any(|(key, value)| key == "WAYLAND_DISPLAY"
                    && value == Some("/run/user/1000/derisk/machines/work.wayland".as_ref()))
        );
    }

    #[test]
    fn names_that_are_not_file_names_get_no_display() {
        let mut machine = Machine {
            name: "work".into(),
            uuid: "u".into(),
            label: Label::Blue,
            state: State::Running,
            cid: Some(3),
            ..Machine::default()
        };
        assert!(has_display(&machine));
        assert_eq!(sandbox(&machine), ["org.libvirt", "work", "u"]);
        for bad in ["", ".", "..", "a/b"] {
            machine.name = bad.into();
            assert!(!has_display(&machine), "{bad:?}");
        }
    }
}
