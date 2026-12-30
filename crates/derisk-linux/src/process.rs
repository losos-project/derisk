//! fork(2), for a process with one thread.

use std::{
    fs, io, mem,
    panic::{AssertUnwindSafe, catch_unwind},
    thread,
    time::{Duration, Instant},
};

use nix::unistd::{ForkResult, Pid};

/// How long to wait for threads that are ending. A thread that was joined
/// stays in `/proc` until the kernel is done with it.
const ENDING: Duration = Duration::from_secs(1);

/// How long between two looks at the threads.
const LOOK: Duration = Duration::from_millis(1);

/// Runs `child` in a new process that is a copy of this one, and returns its
/// ID. Both processes have `state`: `child` gets one copy, and the caller
/// gets the other back.
///
/// The new process exits with the status `child` returns, or 101 when it
/// panics, as a Rust program does. It never returns to the caller's code, and
/// it runs no exit handlers.
///
/// # Errors
/// When this process has more than one thread for longer than a second. Such
/// a copy would have only this thread, and could wait for good on a lock that
/// another one held. Also when `/proc` cannot be read or fork(2) fails.
/// `state` is dropped.
pub fn fork<T>(state: T, child: impl FnOnce(T) -> i32) -> io::Result<(Pid, T)> {
    only_thread()?;
    // SAFETY: this is the process's only thread, and nothing but this thread
    // can start another. So the copy is a whole process, which may do what
    // this one may. It leaves through _exit below.
    match unsafe { nix::unistd::fork() }? {
        ForkResult::Parent { child } => Ok((child, state)),
        ForkResult::Child => {
            let status = match catch_unwind(AssertUnwindSafe(|| child(state))) {
                Ok(status) => status,
                Err(panic) => {
                    // Dropping it could panic again, into the caller's code.
                    mem::forget(panic);
                    101
                }
            };
            // SAFETY: _exit has no preconditions, and does not return.
            unsafe { libc::_exit(status) }
        }
    }
}

/// Waits until this is the process's only thread.
fn only_thread() -> io::Result<()> {
    let start = Instant::now();
    loop {
        let threads = fs::read_dir("/proc/self/task")?.count();
        if threads == 1 {
            return Ok(());
        }
        if start.elapsed() >= ENDING {
            return Err(io::Error::other(format!(
                "a process with {threads} threads cannot fork"
            )));
        }
        thread::sleep(LOOK);
    }
}
