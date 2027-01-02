//! The display manager's runtime directory: the sockets it listens on, and
//! the file that says what is on the screen.

use std::{
    fs,
    io::{self, ErrorKind},
    os::unix::{fs::PermissionsExt, net::UnixListener},
    path::Path,
};

use tracing::{error, warn};

use super::ended::Ended;

/// The file naming what is on the screen, beside the sockets.
/// It holds the PID of the process that keeps the login screen, once that
/// connected, or the session last started, and is gone after someone went
/// back to a session left running. LosOS Desktop reads it to tell whether an
/// update can be logged in to.
const ON_SCREEN: &str = "on-screen";

/// The files here that only have to be there.
enum Marker {
    /// A login screen or a session crashed.
    Crashed,
}

impl Marker {
    fn name(self) -> &'static str {
        match self {
            Self::Crashed => "crashed",
        }
    }
}

/// Where the display manager keeps what lasts as long as it runs.
#[derive(Clone, Copy, Debug)]
pub struct RuntimeDir<'a>(&'a Path);

impl<'a> RuntimeDir<'a> {
    pub fn new(path: &'a Path) -> Self {
        Self(path)
    }

    /// Makes the directory, which anyone may look a name up in and only its
    /// owner may list.
    pub fn create(self) -> io::Result<()> {
        fs::create_dir_all(self.0)?;
        fs::set_permissions(self.0, fs::Permissions::from_mode(0o711))
    }

    /// Records that `worker` has the screen: the greeter's, once the greeter
    /// connected, or a session's. A login screen that keeps dying never
    /// leaves the same PID here for long. Failing to write it is no reason
    /// to keep anyone from logging in.
    pub fn on_screen(self, worker: libc::pid_t) {
        if let Err(e) = fs::write(self.0.join(ON_SCREEN), format!("{worker}\n")) {
            error!("cannot record what is on the screen: {e}");
        }
    }

    /// Records that nothing is on the screen.
    pub fn nothing_on_screen(self) {
        if let Err(e) = Self::remove(&self.0.join(ON_SCREEN)) {
            error!("cannot record that the screen is empty: {e}");
        }
    }

    /// Notes how a login screen or a session `ended`. What crashed may have
    /// done so in the graphics card's driver, which would do it again.
    pub fn ended(self, ended: Ended) {
        if ended != Ended::Crashed {
            return;
        }
        warn!("the desktop crashed: until the next start only the processor draws it");
        if let Err(e) = fs::write(self.0.join(Marker::Crashed.name()), "") {
            error!("cannot record the crash: {e}");
        }
    }

    /// What tells the next one to draw without the card, after a crash.
    pub fn drawing(self) -> Option<String> {
        let crashed = self.0.join(Marker::Crashed.name()).exists();
        crashed.then(|| "MCSAPI_RENDERER=software".to_owned())
    }

    /// Listens at `path`, in place of a socket left there, without blocking.
    pub fn listen(path: &Path) -> io::Result<UnixListener> {
        Self::remove(path)?;
        let listener = UnixListener::bind(path)?;
        listener.set_nonblocking(true)?;
        Ok(listener)
    }

    /// Removes the file at `path`, if there is one.
    fn remove(path: &Path) -> io::Result<()> {
        match fs::remove_file(path) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    /// A directory of the test's own, empty.
    fn scratch(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("derisk-dm-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        path
    }

    #[test]
    fn the_screen_names_the_last_worker_until_it_is_empty() {
        let path = scratch("on-screen");
        let dir = RuntimeDir::new(&path);
        dir.create().unwrap();
        let read = || fs::read_to_string(path.join(ON_SCREEN)).ok();
        // Empty twice over: every round starts by saying so.
        dir.nothing_on_screen();
        assert_eq!(read(), None);
        dir.on_screen(41);
        dir.on_screen(4);
        assert_eq!(read().as_deref(), Some("4\n"));
        dir.nothing_on_screen();
        assert_eq!(read(), None);
        fs::remove_dir_all(&path).unwrap();
    }

    #[test]
    fn after_a_crash_the_processor_draws() {
        let path = scratch("crashed");
        let dir = RuntimeDir::new(&path);
        dir.create().unwrap();
        dir.ended(Ended::Otherwise);
        assert_eq!(dir.drawing(), None);
        dir.ended(Ended::Crashed);
        assert_eq!(dir.drawing().as_deref(), Some("MCSAPI_RENDERER=software"));
        fs::remove_dir_all(&path).unwrap();
    }

    #[test]
    fn a_socket_left_behind_is_replaced() {
        let path = scratch("listen");
        RuntimeDir::new(&path).create().unwrap();
        let socket = path.join("greeter.sock");
        drop(RuntimeDir::listen(&socket).unwrap());
        assert!(socket.exists());
        let listener = RuntimeDir::listen(&socket).unwrap();
        // With nobody connecting, it answers rather than waits.
        assert_eq!(listener.accept().unwrap_err().kind(), ErrorKind::WouldBlock);
        fs::remove_dir_all(&path).unwrap();
    }
}
