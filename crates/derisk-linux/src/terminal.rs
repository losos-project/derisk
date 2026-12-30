//! Terminals: a session's own, and the virtual ones a seat has.

use std::{
    fs::{File, OpenOptions},
    io,
    os::{
        fd::{AsFd, AsRawFd},
        unix::fs::{FileTypeExt, MetadataExt, OpenOptionsExt},
    },
};

use libc::{c_int, c_ulong};

/// The kernel's requests, by their numbers in `linux/vt.h`.
#[derive(Clone, Copy)]
#[repr(u16)]
enum Request {
    GetState = 0x5603,
    Activate = 0x5606,
}

/// Makes `terminal` the controlling terminal of the session this process
/// leads, and takes it from the session that has it. Only root may take one;
/// rustix's `ioctl_tiocsctty` never does.
///
/// # Errors
/// When `terminal` is no terminal, this process leads no session or already
/// has a terminal, or it may not take this one.
pub fn take_controlling_terminal(terminal: impl AsFd) -> io::Result<()> {
    let steal: c_int = 1;
    // SAFETY: TIOCSCTTY takes a number, and reads and writes no memory.
    let status = unsafe { libc::ioctl(terminal.as_fd().as_raw_fd(), libc::TIOCSCTTY, steal) };
    done(status)
}

/// What the virtual terminals are doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    /// The one on the screen.
    pub active: u16,
    /// Those something has open, bit N for VT N, up to 15. The one on the
    /// screen always counts as open: asking opens it.
    pub open: u16,
}

/// The seat's virtual terminals, through `/dev/tty0`: whichever of them is on
/// the screen.
#[derive(Debug)]
pub struct VirtualTerminals(File);

impl VirtualTerminals {
    /// Opens `/dev/tty0`, without making it the controlling terminal.
    ///
    /// # Errors
    /// When it cannot be opened, or is not a virtual terminal.
    pub fn open() -> io::Result<Self> {
        let console = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NOCTTY)
            .open("/dev/tty0")?;
        Self::of(console)
    }

    /// Checks that `console` is a virtual terminal: another device could
    /// take the same request numbers to mean something else.
    fn of(console: File) -> io::Result<Self> {
        let metadata = console.metadata()?;
        let device = (libc::major(metadata.rdev()), libc::minor(metadata.rdev()));
        // 4 is the kernel's TTY_MAJOR; serial ports start at minor 64.
        if metadata.file_type().is_char_device() && matches!(device, (4, 0..=63)) {
            Ok(Self(console))
        } else {
            Err(io::Error::from(io::ErrorKind::InvalidInput))
        }
    }

    /// Which is on the screen, and which are open.
    ///
    /// # Errors
    /// When the kernel does not say.
    pub fn state(&self) -> io::Result<State> {
        /// The kernel's `struct vt_stat`, whose names start with `v_`.
        #[repr(C)]
        #[derive(Default)]
        struct VtStat {
            active: u16,
            signal: u16,
            state: u16,
        }
        let mut state = VtStat::default();
        // SAFETY: on a virtual terminal, which `of` checked, VT_GETSTATE
        // fills a `struct vt_stat`, which VtStat lays out.
        let status = unsafe {
            libc::ioctl(
                self.0.as_raw_fd(),
                Request::GetState as libc::Ioctl,
                &raw mut state,
            )
        };
        done(status)?;
        Ok(State {
            active: state.active,
            open: state.state,
        })
    }

    /// Asks for `vt` to come to the front. The program on the one being left
    /// may take its time, so this returns before the switch.
    ///
    /// # Errors
    /// When there is no such VT, or this process may not switch.
    pub fn activate(&self, vt: u32) -> io::Result<()> {
        // SAFETY: on a virtual terminal, which `of` checked, VT_ACTIVATE
        // takes a number, and reads and writes no memory.
        let status = unsafe {
            libc::ioctl(
                self.0.as_raw_fd(),
                Request::Activate as libc::Ioctl,
                c_ulong::from(vt),
            )
        };
        done(status)
    }
}

/// The error of an ioctl that returned `status`.
fn done(status: c_int) -> io::Result<()> {
    if status == -1 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests;
