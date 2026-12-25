//! PAM conversations, each in a `derisk auth` process that is spoken to in
//! greetd's protocol: the lock screen's password field, and its fingerprint
//! reader beside it.

use std::{
    io::{self, Read, Write},
    path::Path,
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    sync::mpsc,
};

use crate::{
    greetd::{Login, Request, Response},
    worker::spawn_worker,
};

/// Where the display manager hears "switch user": connecting is the request.
pub const SWITCH_USER_SOCKET: &str = "/run/derisk-dm/switch.sock";

/// The PAM service the lock screen authenticates against.
pub const SERVICE: &str = "derisk";

/// The PAM service the lock screen listens to the fingerprint reader
/// through, beside [`SERVICE`]. The lock screen offers the reader only when
/// the system installed this service (`/etc/pam.d/derisk-fingerprint`).
pub const FINGERPRINT_SERVICE: &str = "derisk-fingerprint";

/// One running conversation. Dropping it kills the process, which is how a
/// conversation PAM is still blocked in (a reader waiting for a finger) is
/// ended once the other one unlocked.
pub struct Conversation {
    child: Child,
    to: mpsc::Sender<Request>,
    from: mpsc::Receiver<io::Result<Response>>,
}

/// A child's stdin and stdout as one stream.
struct Pipe {
    stdin: ChildStdin,
    stdout: ChildStdout,
}

impl Read for Pipe {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.stdout.read(buf)
    }
}

impl Write for Pipe {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.stdin.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stdin.flush()
    }
}

impl Conversation {
    /// Starts `program auth` (the `derisk` executable) against `service`.
    ///
    /// # Errors
    ///
    /// Returns why the process could not be started.
    pub fn start(program: &Path, service: &str) -> io::Result<Self> {
        let mut child = Command::new(program)
            .args(["auth", "--service", service])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            let _ = child.kill();
            return Err(io::Error::other("derisk auth has no pipes"));
        };
        let (to, from) = spawn_worker(Pipe { stdin, stdout });
        Ok(Self { child, to, from })
    }

    /// Sends `request`. `false` once the process is gone.
    #[must_use]
    pub fn send(&self, request: Request) -> bool {
        self.to.send(request).is_ok()
    }

    /// The next answer, if one arrived. `Some(Err)` once the process is
    /// gone.
    #[must_use]
    pub fn poll(&self) -> Option<io::Result<Response>> {
        match self.from.try_recv() {
            Ok(answer) => Some(answer),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                Some(Err(io::Error::other("derisk auth stopped")))
            }
        }
    }
}

impl Drop for Conversation {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Whether the system offers the fingerprint reader on the lock screen: it
/// does by installing the PAM service for it.
#[must_use]
pub fn fingerprint_offered() -> bool {
    ["/etc/pam.d", "/usr/lib/pam.d"]
        .iter()
        .any(|dir| Path::new(dir).join(FINGERPRINT_SERVICE).exists())
}

/// Applies what `conversation` answered since the last frame to `login`, and
/// sends what that asks next. A conversation whose process is gone is
/// dropped, and `login` told, so its next request starts a fresh one.
pub fn drive(conversation: &mut Option<Conversation>, login: &mut Login) {
    let Some(conv) = conversation.as_ref() else {
        return;
    };
    while let Some(answer) = conv.poll() {
        match answer {
            Ok(response) => {
                if let Some(next) = login.respond(response)
                    && !conv.send(next)
                {
                    login.disconnected("derisk auth stopped");
                    *conversation = None;
                    return;
                }
            }
            Err(e) => {
                login.disconnected(&e.to_string());
                *conversation = None;
                return;
            }
        }
    }
}
