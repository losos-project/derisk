//! A session bus of the test's own.

use std::{
    io::{BufRead as _, BufReader},
    pin::Pin,
    process::{Child, Command, Stdio},
    time::Duration,
};

use tokio::sync::oneshot;
use zbus::{connection::Builder, export::futures_core::Stream};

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
        let config = dir.join(format!("derisk-notifications-{}.conf", std::process::id()));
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

/// The next item of `stream`, failing the test after ten seconds
/// rather than hanging it.
pub(super) async fn next<S: Stream>(stream: &mut Pin<Box<S>>) -> S::Item {
    let (expire, expired) = oneshot::channel::<()>();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(10));
        let _ = expire.send(());
    });
    tokio::select! {
        item = std::future::poll_fn(|cx| stream.as_mut().poll_next(cx)) => {
            item.expect("the stream ended")
        }
        _ = expired => panic!("timed out"),
    }
}
