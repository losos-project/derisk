//! greetd's side of the login screen: what it answers, what is sent, and
//! the clock that drives both.

use std::{
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use derisk_login::{
    backlight::{self, Field},
    greetd::{Phase, Request},
};
use derisk_time::Clock;
use gpui::{Context, Focusable as _, Window};
use tracing::{error, info};

use super::Greeter;

impl Greeter {
    /// How often it looks for greetd's answers while one is awaited or the
    /// screen moves, and while it waits for a key.
    const BUSY: Duration = Duration::from_millis(16);
    const IDLE: Duration = Duration::from_millis(250);

    /// Looks again, now and then, for what arrives between frames.
    pub(super) fn start_ticking(&self, window: &Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| {
            loop {
                let wait = this.update(cx, |this, _| this.pace()).unwrap_or(Self::IDLE);
                cx.background_executor().timer(wait).await;
                if this
                    .update_in(cx, |this, window, cx| this.tick(window, cx))
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }

    /// Whether something is awaited or moving, so frames matter.
    fn busy(&self) -> bool {
        self.switching.is_some()
            || self.arrival.moving()
            || matches!(
                self.login.phase(),
                Phase::Waiting | Phase::Starting | Phase::Cancelling { .. } | Phase::Started
            )
    }

    fn pace(&self) -> Duration {
        if self.busy() { Self::BUSY } else { Self::IDLE }
    }

    fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.clock_read.elapsed() >= Duration::from_secs(1) {
            self.clock_read = Instant::now();
            let clock = Clock::now_local();
            if clock != std::mem::replace(&mut self.clock, clock) {
                cx.notify();
            }
        }
        self.poll(window, cx);
        if self.busy() {
            cx.notify();
        }
    }

    /// Sends `request`, if there is one.
    pub(super) fn send(&mut self, request: Option<Request>, cx: &mut Context<Self>) {
        if let Some(request) = request
            && self.to_greetd.send(request).is_err()
        {
            self.lost("the connection closed", cx);
        }
    }

    /// greetd is gone, so no login can finish here. Exit, and greetd (if it
    /// is still running) starts a fresh greeter.
    fn lost(&mut self, error: &str, cx: &mut Context<Self>) {
        error!("lost greetd: {error}");
        self.login.disconnected(error);
        cx.quit();
    }

    /// Goes to `user`'s running session instead of logging them in again:
    /// logind makes it the seat's active session, it shows its own lock
    /// screen, and this greeter is no longer needed.
    pub(super) fn switch_to(&mut self, user: usize) {
        let Some(session) = self.users.get(user).and_then(|u| u.session.clone()) else {
            return;
        };
        if self.switching.is_some() {
            return;
        }
        info!("switching to a running session");
        let (done, result) = mpsc::channel();
        thread::spawn(move || {
            let out = Command::new("loginctl")
                .args(["activate", &session])
                .stdin(Stdio::null())
                .output();
            let _ = done.send(match out {
                Ok(out) if out.status.success() => Ok(()),
                Ok(out) => Err(String::from_utf8_lossy(&out.stderr).trim().to_owned()),
                Err(e) => Err(e.to_string()),
            });
        });
        self.switching = Some(result);
    }

    /// Applies what arrived since the last look.
    fn poll(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(result) = self.switching.as_ref().and_then(|r| r.try_recv().ok()) {
            self.switching = None;
            match result {
                Ok(()) => cx.quit(),
                Err(e) => {
                    error!("cannot switch to the session: {e}");
                    self.login.tell("Could not switch to that session", true);
                }
            }
        }
        loop {
            match self.from_greetd.try_recv() {
                Ok(Ok(response)) => {
                    let next = self.login.respond(response);
                    self.send(next, cx);
                }
                Ok(Err(e)) => return self.lost(&e.to_string(), cx),
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => return self.lost("worker stopped", cx),
            }
        }
        self.dim_for_password();
        if *self.login.phase() == Phase::Started && !self.arrival.leaving() {
            // The display manager logs the session; logind records whose it is.
            info!("starting the session");
            self.arrival.leave();
        }
        // The session starts once the screen has closed round the dot.
        if self.arrival.left() {
            cx.quit();
        }
        self.follow_question(window, cx);
        if self.shown.stage() != super::stage::Stage::Busy
            && !self.field.focus_handle(cx).is_focused(window)
        {
            self.focus(window, cx);
        }
    }

    /// Turns the backlight down while a password is typed.
    fn dim_for_password(&mut self) {
        let phase = self.login.phase();
        let field = Field {
            shown: !matches!(phase, Phase::Starting | Phase::Started),
            typed: matches!(phase, Phase::Prompt { secret: true, .. })
                && !self.login.answer.is_empty(),
            checking: *phase == Phase::Waiting,
        };
        if let Some((name, level)) = self.dim.update(field, Instant::now())
            && let Err(e) = backlight::set(&name, level)
        {
            error!("cannot set the backlight: {e}");
        }
    }
}
