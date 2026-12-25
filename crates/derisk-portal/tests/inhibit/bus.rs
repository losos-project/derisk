//! A session bus of the tests' own.

use std::{
    io::{BufRead as _, BufReader},
    process::{Child, Command, Stdio},
};

use ashpd::zbus::{Connection, connection::Builder};

/// A private bus, stopped when dropped.
pub struct Bus {
    daemon: Child,
    address: String,
}

impl Bus {
    /// `None` when `dbus-daemon` is not installed or does not start. It gets
    /// a configuration of its own, for Nix's daemon has none.
    pub fn start() -> Option<Self> {
        let dir = std::env::temp_dir();
        let name = format!("derisk-inhibit-{:?}.conf", std::thread::current().id());
        let config = dir.join(name.replace(['(', ')'], ""));
        let text = format!(
            "<busconfig><type>session</type><listen>unix:dir={}</listen>\
             <auth>EXTERNAL</auth><policy context=\"default\">\
             <allow send_destination=\"*\"/><allow receive_sender=\"*\"/>\
             <allow own=\"*\"/></policy></busconfig>",
            dir.display()
        );
        std::fs::write(&config, text).ok()?;
        let mut daemon = Command::new("dbus-daemon")
            .arg(format!("--config-file={}", config.display()))
            .args(["--nofork", "--print-address=1"])
            .stdout(Stdio::piped())
            .spawn()
            .ok()?;
        let mut address = String::new();
        let _ = BufReader::new(daemon.stdout.take()?).read_line(&mut address);
        let _ = std::fs::remove_file(&config);
        let address = address.trim().to_owned();
        let bus = Self { daemon, address };
        (!bus.address.is_empty()).then_some(bus)
    }

    pub async fn connect(&self) -> Connection {
        Builder::address(self.address.as_str())
            .build()
            .await
            .unwrap()
    }
}

impl Drop for Bus {
    fn drop(&mut self) {
        let _ = self.daemon.kill();
        let _ = self.daemon.wait();
    }
}
