//! How a session's process ended.

use nix::{
    errno::Errno,
    sys::{
        signal::Signal,
        wait::{WaitPidFlag, WaitStatus, waitpid},
    },
    unistd::Pid,
};

/// What is known of a process that is no longer there.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Ended {
    /// By a fault of its own, as when a graphics card's driver gives up.
    Crashed,
    /// Because it was done, or was told to.
    Otherwise,
}

impl Ended {
    /// How `pid` ended, reaping it, if it has.
    pub(super) fn already(pid: libc::pid_t) -> Option<Self> {
        match waitpid(Pid::from_raw(pid), Some(WaitPidFlag::WNOHANG)) {
            Ok(WaitStatus::StillAlive) => None,
            // An error counts as ended: there is no such child any more, or
            // it was reaped just now and nix has no name for the signal that
            // ended it.
            ended => Some(ended.map_or(Self::Otherwise, Self::of)),
        }
    }

    /// Waits for `pid` to end.
    pub(super) fn wait(pid: libc::pid_t) -> Self {
        loop {
            match waitpid(Pid::from_raw(pid), None) {
                Err(Errno::EINTR) => {}
                ended => return ended.map_or(Self::Otherwise, Self::of),
            }
        }
    }

    /// The status with which the worker that waited for it says so.
    pub(super) fn status(self) -> i32 {
        match self {
            Self::Crashed => 86,
            Self::Otherwise => 0,
        }
    }

    fn of(status: WaitStatus) -> Self {
        let signal = match status {
            WaitStatus::Exited(_, code) if code == Self::Crashed.status() => return Self::Crashed,
            // What a program says that waited for the one that was killed.
            WaitStatus::Exited(_, code) => Signal::try_from(code - 128).ok(),
            WaitStatus::Signaled(_, signal, _) => Some(signal),
            _ => None,
        };
        match signal {
            Some(
                Signal::SIGABRT
                | Signal::SIGBUS
                | Signal::SIGFPE
                | Signal::SIGILL
                | Signal::SIGSEGV
                | Signal::SIGSYS
                | Signal::SIGTRAP,
            ) => Self::Crashed,
            _ => Self::Otherwise,
        }
    }
}

#[cfg(test)]
mod tests;
