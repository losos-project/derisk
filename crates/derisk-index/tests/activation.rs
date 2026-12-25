//! The service on a socket that systemd passes as descriptor 3.

#![cfg(feature = "service")]

use std::{
    fs,
    os::{fd::OwnedFd, unix::net::UnixListener},
    path::PathBuf,
    process::{Child, Command},
};

use derisk_index::Client;

/// The service, started as `derisk-index.socket` starts it, and its files.
struct Service {
    dir: PathBuf,
    child: Child,
}

impl Service {
    fn start() -> Self {
        let dir = std::env::temp_dir().join(format!("derisk-index-passed-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("home")).unwrap();
        let listener = UnixListener::bind(dir.join("passed.sock")).unwrap();
        // The shell's PID is the service's, which LISTEN_PID has to name.
        let child = Command::new("/bin/sh")
            .arg("-c")
            .arg("exec env LISTEN_PID=$$ LISTEN_FDS=1 \"$0\" --home \"$1/home\" --index \"$1/index\" 3<&0 0</dev/null")
            .arg(env!("CARGO_BIN_EXE_derisk-index"))
            .arg(&dir)
            .env("HOME", dir.join("home"))
            .env("XDG_CONFIG_HOME", dir.join("config"))
            .env("XDG_RUNTIME_DIR", dir.join("run"))
            .stdin(OwnedFd::from(listener))
            .spawn()
            .unwrap();
        Self { dir, child }
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn answers_on_the_socket_systemd_passed() {
    let service = Service::start();
    let mut client = Client::connect(&service.dir.join("passed.sock")).unwrap();
    assert_eq!(client.search("nothing", 5).unwrap(), Vec::new());
    // It bound no socket of its own beside the one it was given.
    assert!(!service.dir.join("run").exists());
}
