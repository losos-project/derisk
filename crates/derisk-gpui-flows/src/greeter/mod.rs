//! `derisk-gpui greeter`: the login screen.
//!
//! The compositor under `derisk greeter` starts this as an overlay over the
//! whole output. It asks who is logging in and then whatever PAM asks, through
//! greetd's protocol on `$GREETD_SOCK` (see [`derisk_login::greetd`]), and
//! exits once greetd has a session to start. The conversation's state is
//! [`derisk_login::greetd::Login`]; this draws it and moves its messages.

mod people;
mod render;
mod run;
pub(crate) mod stage;
mod talk;
#[cfg(test)]
mod tests;

use std::{sync::mpsc, time::Instant};

use derisk_login::{
    backlight::PasswordDim,
    greetd::{Login, Request, Response},
    users::LoginUser,
};
use derisk_time::Clock;
use gpui::{AppContext as _, Context, Entity, Subscription, Window};
use mcsapi_components_gpui::TextInput;

pub use run::run;
use stage::Shown;

use crate::typed_layout::TypedLayout;
use derisk_gpui_kit::login::{Arrival, Probe};

/// The login screen's root view.
pub struct Greeter {
    login: Login,
    users: Vec<LoginUser>,
    to_greetd: mpsc::Sender<Request>,
    from_greetd: mpsc::Receiver<std::io::Result<Response>>,
    /// `loginctl activate` going back to someone's running session: its
    /// result arrives here, and the greeter exits once it worked.
    switching: Option<mpsc::Receiver<Result<(), String>>>,
    field: Entity<TextInput>,
    shown: Shown,
    field_edits: Option<Subscription>,
    probe: Probe,
    arrival: Arrival,
    typed: Entity<TypedLayout>,
    clock: Clock,
    clock_read: Instant,
    dim: PasswordDim,
    keys: Option<Subscription>,
}

impl Greeter {
    /// A login screen for `login` that talks to greetd through the worker
    /// whose channels these are, offering `users`. With `auto_submit`,
    /// the first question goes out at once, for a user already chosen.
    pub fn new(
        (login, users, auto_submit): (Login, Vec<LoginUser>, bool),
        (to_greetd, from_greetd): (
            mpsc::Sender<Request>,
            mpsc::Receiver<std::io::Result<Response>>,
        ),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let probe = Probe::default();
        let shown = Shown::of(&login);
        let field = shown.field(&login, cx);
        let mut greeter = Self {
            login,
            users,
            to_greetd,
            from_greetd,
            switching: None,
            field,
            shown,
            field_edits: None,
            arrival: Arrival::new(probe.clone()),
            probe,
            typed: cx.new(TypedLayout::new),
            clock: Clock::now_local(),
            clock_read: Instant::now(),
            dim: PasswordDim::system(),
            keys: None,
        };
        greeter.watch_field(cx);
        greeter.watch_keys(cx);
        greeter.focus(window, cx);
        if auto_submit {
            let request = greeter.login.submit();
            greeter.send(request, cx);
        }
        Self::start_ticking(window, cx);
        window.set_window_title("derisk greeter");
        greeter
    }
}
