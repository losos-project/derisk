//! A session bus of the tests' own.

use std::{
    io::{BufRead as _, BufReader},
    process::{Child, Command, Stdio},
};

use zbus::connection::Builder;

/// A private session bus, killed when dropped.
pub(super) struct Bus {
    daemon: Child,
    address: String,
}

impl Bus {
    /// `None` when `dbus-daemon` is not installed or does not start.
    /// It gets a configuration of its own: the system's session one
    /// may be missing (Nix's daemon looks in an `/etc` it has none in).
    pub(super) fn start() -> Option<Self> {
        let dir = std::env::temp_dir();
        let config = dir.join(format!(
            "derisk-notifications-{}-{:?}.conf",
            std::process::id(),
            std::thread::current().id(),
        ));
        std::fs::write(
            &config,
            format!(
                "<busconfig><type>session</type>\
                 <listen>unix:dir={}</listen><auth>EXTERNAL</auth>\
                 <policy context=\"default\"><allow send_destination=\"*\"/>\
                 <allow receive_sender=\"*\"/><allow own=\"*\"/></policy>\
                 </busconfig>",
                dir.display()
            ),
        )
        .ok()?;
        let mut daemon = Command::new("dbus-daemon")
            .arg(format!("--config-file={}", config.display()))
            .args(["--nofork", "--print-address=1"])
            .stdout(Stdio::piped())
            .spawn()
            .ok()?;
        let mut address = String::new();
        let read = BufReader::new(daemon.stdout.take()?).read_line(&mut address);
        let _ = std::fs::remove_file(&config);
        if read.is_err() || address.trim().is_empty() {
            let _ = daemon.kill();
            let _ = daemon.wait();
            return None;
        }
        Some(Self {
            daemon,
            address: address.trim().to_owned(),
        })
    }

    pub(super) fn builder(&self) -> Builder<'static> {
        Builder::address(self.address.as_str())
    }
}

impl Drop for Bus {
    fn drop(&mut self) {
        let _ = self.daemon.kill();
        let _ = self.daemon.wait();
    }
}
