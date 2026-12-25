//! swayidle running for the session ([`derisk_actions::idle`]).

use std::io::{BufRead as _, BufReader};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, SyncSender};
use std::thread;
use std::time::{Duration, Instant};

use derisk_actions::idle::{self, Event, SleepLocks};
use derisk_settings_model::Power;
use tracing::{debug, warn};

/// swayidle, its lines read on a thread of their own into `events`.
pub(super) struct IdleWatch {
    child: Child,
    /// Where [`idle::SLEEP_DONE`] goes.
    pub(super) stdin: ChildStdin,
    events: Receiver<Event>,
    /// Sleep waits for the lock screen, which the next frame draws.
    pub(super) sleep_waiting: bool,
    /// The settings its timeouts come from.
    pub(super) power: Power,
}

impl IdleWatch {
    pub(super) fn start(power: Power, wayland_display: &str) -> Option<Self> {
        let argv = idle::argv(&power);
        let mut child = Command::new(&argv[0])
            .args(&argv[1..])
            .env("WAYLAND_DISPLAY", wayland_display)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .inspect_err(|e| warn!("swayidle: {e}"))
            .ok()?;
        let stdout = child.stdout.take()?;
        let stdin = child.stdin.take()?;
        // A handful of lines a minute at most; a full queue means the
        // session stopped reading, and the thread stops with it.
        let (send, events) = mpsc::sync_channel(16);
        thread::spawn(move || {
            // Dropped, and the wait with it, once the machine is used again
            // or swayidle ends.
            let mut waiting = None;
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { return };
                match Event::parse(&line) {
                    Some(Event::Suspend) => {
                        let minute = Duration::from_secs(60);
                        let wait = SuspendWait::start(send.clone(), minute, SleepLocks::held);
                        waiting = Some(wait);
                    }
                    Some(Event::Awake) => waiting = None,
                    Some(event) if send.send(event).is_err() => return,
                    _ => {}
                }
            }
            drop(waiting);
        });
        Some(Self {
            child,
            stdin,
            events,
            sleep_waiting: false,
            power,
        })
    }

    /// What swayidle reported since the tick at `last`.
    pub(super) fn reported(&self, last: Option<Instant>) -> Vec<Event> {
        Self::current(&self.events, last)
    }

    /// The `events` that still hold. A session behind another one does not
    /// tick while swayidle counts on, so after a gap somebody has just come
    /// back to it: it locks, but neither dims nor suspends under them.
    fn current(events: &Receiver<Event>, last: Option<Instant>) -> Vec<Event> {
        let away = last.is_some_and(|t| t.elapsed() >= Duration::from_secs(5));
        events
            .try_iter()
            .filter(|event| !(away && matches!(event, Event::Dim | Event::Suspend)))
            .collect()
    }

    pub(super) fn running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }
}

impl Drop for IdleWatch {
    /// The reader thread ends at the end of swayidle's output.
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A suspend that is due and waits until nothing holds a lock against
/// sleeping. Dropping it calls the suspend off.
struct SuspendWait {
    _still_idle: Sender<()>,
}

impl SuspendWait {
    /// Sends [`Event::Suspend`] to `events` once `held` says no, which it is
    /// asked now and then once every `recheck`.
    fn start(
        events: SyncSender<Event>,
        recheck: Duration,
        held: impl Fn() -> bool + Send + 'static,
    ) -> Self {
        let (still_idle, used) = mpsc::channel::<()>();
        thread::spawn(move || {
            while held() {
                debug!("not suspending: something holds a lock against sleeping");
                if used.recv_timeout(recheck) != Err(RecvTimeoutError::Timeout) {
                    return;
                }
            }
            let _ = events.send(Event::Suspend);
        });
        Self {
            _still_idle: still_idle,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::*;

    const SOON: Duration = Duration::from_millis(200);

    #[test]
    fn suspends_at_once_without_a_lock() {
        let (send, events) = mpsc::sync_channel(1);
        let _wait = SuspendWait::start(send, SOON / 10, || false);
        assert_eq!(events.recv_timeout(SOON * 10), Ok(Event::Suspend));
    }

    #[test]
    fn suspends_once_the_lock_is_gone() {
        let locked = Arc::new(AtomicBool::new(true));
        let (send, events) = mpsc::sync_channel(1);
        let held = Arc::clone(&locked);
        let _wait = SuspendWait::start(send, SOON / 10, move || held.load(Ordering::Relaxed));
        assert_eq!(events.recv_timeout(SOON), Err(RecvTimeoutError::Timeout));
        locked.store(false, Ordering::Relaxed);
        assert_eq!(events.recv_timeout(SOON * 10), Ok(Event::Suspend));
    }

    #[test]
    fn coming_back_to_a_session_locks_but_does_not_suspend() {
        let (send, events) = mpsc::sync_channel(8);
        let queue = [Event::Dim, Event::Lock, Event::Suspend, Event::Sleep];
        let queued = || queue.iter().for_each(|event| send.send(*event).unwrap());
        queued();
        let last = Instant::now().checked_sub(Duration::from_secs(60));
        assert_eq!(
            IdleWatch::current(&events, last),
            [Event::Lock, Event::Sleep]
        );
        queued();
        assert_eq!(IdleWatch::current(&events, Some(Instant::now())), queue);
    }

    #[test]
    fn a_machine_in_use_again_does_not_suspend() {
        let (send, events) = mpsc::sync_channel(1);
        let wait = SuspendWait::start(send, SOON / 10, || true);
        drop(wait);
        // The wait let go of the queue without a word in it.
        assert_eq!(
            events.recv_timeout(SOON * 10),
            Err(RecvTimeoutError::Disconnected)
        );
    }
}
