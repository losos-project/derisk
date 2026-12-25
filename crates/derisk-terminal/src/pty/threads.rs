//! What the reader and the writer thread run, and the eventfd that stops
//! them.

use std::{
    fs::File,
    io::{self, Read, Write},
    os::fd::{AsFd, OwnedFd},
};

use crossbeam_channel::{Receiver, Sender};
use rustix::event::{EventfdFlags, PollFd, PollFlags};

/// The eventfd that tells both threads to stop.
pub struct Stop(OwnedFd);

impl Stop {
    /// Not signalled yet.
    ///
    /// # Errors
    ///
    /// When the process may open no more files.
    pub fn new() -> io::Result<Self> {
        Ok(Self(rustix::event::eventfd(
            0,
            EventfdFlags::CLOEXEC | EventfdFlags::NONBLOCK,
        )?))
    }

    /// Wakes both threads for good: the counter never goes back to zero.
    pub fn signal(&self) {
        let _ = rustix::io::write(&self.0, &1u64.to_ne_bytes());
    }
}

/// Waits until `fd` is ready for `flags`. `false` once stopped.
fn wait(fd: &impl AsFd, flags: PollFlags, stop: &Stop) -> bool {
    loop {
        let mut fds = [PollFd::new(fd, flags), PollFd::new(&stop.0, PollFlags::IN)];
        match rustix::event::poll(&mut fds, None) {
            Ok(_) if !fds[1].revents().is_empty() => return false,
            Ok(_) => return true,
            Err(rustix::io::Errno::INTR) => {}
            Err(_) => return false,
        }
    }
}

/// Copies the shell's output to `output` until the shell is gone, the
/// window's end of the channel is, or `stop` is signalled; `wake` is called
/// after each chunk so the window's event loop looks at the channel. The pty
/// is non-blocking (`alacritty_terminal` sets it so), hence the poll.
pub fn read(mut pty: &File, stop: &Stop, output: &Sender<Vec<u8>>, wake: impl Fn()) {
    let mut buffer = vec![0; 64 * 1024];
    loop {
        if !wait(&pty, PollFlags::IN, stop) {
            return;
        }
        match pty.read(&mut buffer) {
            Ok(0) => return,
            Ok(n) => {
                if output.send(buffer[..n].to_vec()).is_err() {
                    return;
                }
                wake();
            }
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) => {}
            // EIO: every process holding the pty's other end has exited.
            Err(_) => return,
        }
    }
}

/// Writes what the window sends until it hangs up or `stop` is signalled.
pub fn write(mut pty: &File, stop: &Stop, input: Receiver<Vec<u8>>) {
    for bytes in input {
        let mut rest = &bytes[..];
        while !rest.is_empty() {
            match pty.write(rest) {
                Ok(n) => rest = &rest[n..],
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    // The shell is not reading; wait for room, or the end.
                    if !wait(&pty, PollFlags::OUT, stop) {
                        return;
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => return,
            }
        }
    }
}
