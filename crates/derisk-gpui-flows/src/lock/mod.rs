//! `derisk-gpui lock`: the lock screen.
//!
//! The session starts this as an overlay over the whole output when the
//! screen locks, and the session's windows are not drawn until it exits. It
//! asks PAM, through `derisk auth` processes (see
//! [`derisk_login::conversation`]), for the password and, where the system
//! has a reader, the fingerprint; it exits with status 0 once either was
//! accepted. Anything else it exits with, a crash included, leaves the
//! screen locked: the session starts it again then.

mod picture;
mod render;
mod run;
mod talk;
#[cfg(test)]
mod tests;

use std::{path::PathBuf, time::Instant};

use derisk_login::{backlight::PasswordDim, conversation::Conversation, lock::LockScreen};
use derisk_time::Clock;
use gpui::{AppContext as _, Context, Entity, Subscription, Window};
use mcsapi_components_gpui::TextInput;

pub use run::{Options, run};

use crate::{greeter::stage::Shown, typed_layout::TypedLayout};

/// The lock screen's root view.
pub struct LockView {
    lock: LockScreen,
    user: String,
    /// Whether "Switch user" shows: a display manager can show a login
    /// screen beside this session.
    switch: bool,
    /// The `derisk` executable, which holds the PAM conversations.
    program: PathBuf,
    auth: Option<Conversation>,
    reader: Option<Conversation>,
    field: Entity<TextInput>,
    shown: Shown,
    field_edits: Option<Subscription>,
    keys: Option<Subscription>,
    typed: Entity<TypedLayout>,
    clock: Clock,
    clock_read: Instant,
    dim: PasswordDim,
}

impl LockView {
    /// A lock screen for `options.user`.
    pub fn new(options: &Options, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut lock = LockScreen::default();
        let fingerprint = derisk_login::conversation::fingerprint_offered();
        let start = lock.lock(&options.user, fingerprint);
        let shown = Shown::of(&lock.login);
        let field = shown.field(&lock.login, cx);
        let mut view = Self {
            lock,
            user: options.user.clone(),
            switch: options.switch,
            program: options.program.clone(),
            auth: None,
            reader: None,
            field,
            shown,
            field_edits: None,
            keys: None,
            typed: cx.new(TypedLayout::new),
            clock: Clock::now_local(),
            clock_read: Instant::now(),
            dim: PasswordDim::system(),
        };
        // PAM starts asking at once, so the field shows what this stack
        // wants and the reader is listening before anything is typed.
        if let Some((first, reader)) = start {
            view.send_auth(first);
            view.start_reader(reader);
        }
        view.watch_field(cx);
        view.watch_keys(cx);
        view.focus(window, cx);
        Self::start_ticking(window, cx);
        window.set_window_title("derisk lock");
        view
    }
}
