//! Lock requests from logind.

use std::{
    process::{Child, Command as ProcessCommand, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use derisk_actions::systemd;
use mcsapi_compositor::Remote;
use tracing::warn;

use super::session::Session;

const LOCK_WATCH_RETRY_MIN: Duration = Duration::from_secs(1);

const LOCK_WATCH_RETRY_MAX: Duration = Duration::from_secs(30);

/// Locks the screen whenever logind sends this session `Lock`, until the
/// session ends or `busctl wait` stops working.
pub(super) struct LockWatch {
    child: Arc<Mutex<Option<Child>>>,
    stopping: Arc<AtomicBool>,
}

impl LockWatch {
    pub(super) fn start(path: String, remote: Remote<Session>) -> Self {
        let child = Arc::new(Mutex::new(None::<Child>));
        let stopping = Arc::new(AtomicBool::new(false));
        let watch = Self {
            child: child.clone(),
            stopping: stopping.clone(),
        };
        std::thread::spawn(move || {
            let argv = systemd::lock_signal_argv(&path);
            let mut backoff = LOCK_WATCH_RETRY_MIN;
            loop {
                match wait_for_lock(&argv, &child, &stopping) {
                    Ok(true) => {
                        backoff = LOCK_WATCH_RETRY_MIN;
                        if !remote.run(Session::lock_screen) {
                            return;
                        }
                    }
                    Ok(false) => return,
                    // A bus restart or a missing busctl must not turn lock
                    // requests off for the rest of the session: keep trying,
                    // more slowly, until the session ends.
                    Err(e) => {
                        warn!(
                            "lost logind lock requests ({e}); retrying in {}s",
                            backoff.as_secs()
                        );
                        if !sleep_unless_stopped(backoff, &stopping) {
                            return;
                        }
                        backoff = (backoff * 2).min(LOCK_WATCH_RETRY_MAX);
                    }
                }
            }
        });
        watch
    }

    /// Ends the watch and the `busctl` it is waiting in, so a session that
    /// closes leaves no process behind.
    pub(super) fn stop(self) {
        self.stopping.store(true, Ordering::SeqCst);
        if let Ok(mut child) = self.child.lock()
            && let Some(mut child) = child.take()
        {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// Runs one `busctl wait`. Returns whether the signal arrived, or `false`
/// when the watch was stopped.
fn wait_for_lock(
    argv: &[String],
    slot: &Mutex<Option<Child>>,
    stopping: &AtomicBool,
) -> std::io::Result<bool> {
    {
        let mut slot = slot.lock().map_err(|_| std::io::Error::other("poisoned"))?;
        if stopping.load(Ordering::SeqCst) {
            return Ok(false);
        }
        let (program, arguments) = argv.split_first().ok_or(std::io::ErrorKind::InvalidInput)?;
        *slot = Some(
            ProcessCommand::new(program)
                .args(arguments)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()?,
        );
    }
    // The child stays in the slot, where stop() can kill it; poll it rather
    // than block in wait() while holding the lock.
    loop {
        let mut slot = slot.lock().map_err(|_| std::io::Error::other("poisoned"))?;
        let Some(child) = slot.as_mut() else {
            return Ok(false);
        };
        if let Some(status) = child.try_wait()? {
            let mut stderr = String::new();
            if let Some(mut pipe) = child.stderr.take() {
                let _ = std::io::Read::read_to_string(&mut pipe, &mut stderr);
            }
            *slot = None;
            if stopping.load(Ordering::SeqCst) {
                return Ok(false);
            }
            if status.success() {
                return Ok(true);
            }
            return Err(std::io::Error::other(stderr.trim().to_owned()));
        }
        drop(slot);
        std::thread::sleep(Duration::from_millis(250));
    }
}

/// Sleeps for `delay`, waking early when the watch is stopped. Returns
/// whether the watch should go on.
pub(super) fn sleep_unless_stopped(delay: Duration, stopping: &AtomicBool) -> bool {
    let until = Instant::now() + delay;
    while Instant::now() < until {
        if stopping.load(Ordering::SeqCst) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    !stopping.load(Ordering::SeqCst)
}
