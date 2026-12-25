//! PAM's side of the lock screen: its answers, what is sent, and the clock.

use std::time::{Duration, Instant};

use derisk_login::{
    backlight::{self, Field},
    conversation::{Conversation, FINGERPRINT_SERVICE, SERVICE, drive},
    greetd::{Phase, Request},
};
use derisk_time::Clock;
use gpui::{Context, Focusable as _, Window};
use tracing::{error, info, warn};

use super::LockView;
use crate::greeter::stage::{Shown, Stage};

impl LockView {
    /// Starts one `derisk auth` conversation, logging when it cannot.
    fn start(program: &std::path::Path, service: &str) -> Option<Conversation> {
        Conversation::start(program, service)
            .inspect_err(|error| warn!("starting derisk auth for {service}: {error}"))
            .ok()
    }

    /// How often it looks for PAM's answers.
    const TICK: Duration = Duration::from_millis(100);

    /// Looks again, now and then, for what arrives between frames: both
    /// conversations answer on their own, the reader's whenever a finger
    /// lands.
    pub(super) fn start_ticking(window: &Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(Self::TICK).await;
                if this.update_in(cx, super::LockView::tick).is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.clock_read.elapsed() >= Duration::from_secs(1) {
            self.clock_read = Instant::now();
            self.clock = Clock::now_local();
            cx.notify();
        }
        drive(&mut self.auth, &mut self.lock.login);
        if let Some(reader) = self.lock.fingerprint.as_mut() {
            drive(&mut self.reader, reader);
        }
        if self.lock.poll() {
            // Ends whichever conversation is still waiting, the reader's
            // usually: it is killed, as PAM cannot be interrupted.
            self.auth = None;
            self.reader = None;
            info!("screen unlocked");
            self.dim_for_password(true);
            cx.quit();
            return;
        }
        self.dim_for_password(false);
        self.follow_question(window, cx);
        if self.shown.stage() != Stage::Busy && !self.field.focus_handle(cx).is_focused(window) {
            self.focus(window, cx);
        }
        cx.notify();
    }

    /// Replaces the field when the question changed.
    fn follow_question(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = Shown::of(&self.lock.login);
        if now == self.shown {
            return;
        }
        self.shown = now;
        self.field = self.shown.field(&self.lock.login, cx);
        self.watch_field(cx);
        self.focus(window, cx);
    }

    /// Takes what is typed into the conversation's state.
    pub(super) fn watch_field(&mut self, cx: &mut Context<Self>) {
        let stage = self.shown.stage();
        self.field_edits = Some(cx.observe(&self.field, move |this: &mut Self, field, cx| {
            if let Stage::Prompt { .. } = stage {
                field
                    .read(cx)
                    .text()
                    .clone_into(&mut this.lock.login.answer);
            }
            cx.notify();
        }));
    }

    /// The field is the only thing that takes keys, so it keeps the focus.
    pub(super) fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.field.update(cx, |field, cx| field.focus(window, cx));
    }

    /// Sends the field's next request, starting its conversation first if
    /// there is none (it stopped, or never started).
    pub(super) fn send_auth(&mut self, request: Request) {
        if self.auth.is_none() {
            self.auth = Self::start(&self.program, SERVICE);
        }
        let sent = self.auth.as_ref().is_some_and(|auth| auth.send(request));
        if !sent {
            self.auth = None;
            self.lock
                .login
                .disconnected("derisk auth could not be started");
        }
    }

    /// Starts the reader's conversation with its first request.
    pub(super) fn start_reader(&mut self, request: Option<Request>) {
        self.reader = request.and_then(|request| {
            let reader = Self::start(&self.program, FINGERPRINT_SERVICE)?;
            // One that has stopped already says so the next time it is asked.
            let _ = reader.send(request);
            Some(reader)
        });
    }

    /// A key: wakes a reader that stopped listening.
    pub(super) fn wake_reader(&mut self) {
        if let Some(request) = self.lock.wake_fingerprint() {
            let request = Some(request);
            self.start_reader(request);
            if self.reader.is_none() {
                // Simply no longer offered until the next lock.
                self.lock.fingerprint = None;
            }
        }
    }

    /// Asks the display manager for its login screen beside this session.
    pub(super) fn switch_user() {
        match std::os::unix::net::UnixStream::connect(
            derisk_login::conversation::SWITCH_USER_SOCKET,
        ) {
            Ok(_) => info!("asked for the login screen"),
            Err(e) => warn!("cannot ask the display manager to switch user: {e}"),
        }
    }

    /// Turns the backlight down while a password is typed, and back up once
    /// it is not (always, when `off`: the screen is going).
    fn dim_for_password(&mut self, off: bool) {
        let login = &self.lock.login;
        let secret = matches!(login.phase(), Phase::Prompt { secret: true, .. });
        let field = Field {
            shown: !off,
            typed: secret && !login.answer.is_empty(),
            checking: *login.phase() == Phase::Waiting,
        };
        if let Some((name, level)) = self.dim.update(field, Instant::now())
            && let Err(e) = backlight::set(&name, level)
        {
            error!("cannot set the backlight: {e}");
        }
    }
}
