//! `derisk greeter`: the lock screen as a login screen, for greetd.
//!
//! greetd, or `derisk display-manager`, runs this as its greeter, straight on
//! the seat's VT (mcsapi-compositor drives the display itself when there is no
//! session to nest in). `derisk-gpui greeter` draws it: the lock screen's look
//! over an empty output, asking who is logging in and relaying PAM's questions
//! from greetd. Once greetd has authenticated the user it asks for the session
//! command and exits; greetd starts the session when the greeter is gone.
//!
//! Nothing here checks a password. greetd owns PAM and the logind session,
//! which is what lets the session it opens be a real login (`pam_systemd`,
//! `pam_systemd_home` unlocking the home area) rather than a process the
//! greeter forked.

pub mod bare;

pub use derisk_login::session::{Options, session_of};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Runs the greeter until greetd has a session to start, or is gone.
///
/// # Errors
/// When it has no session to start, greetd did not start it, or it cannot be shown.
pub fn run(options: &Options) -> Result {
    if options.command.is_empty() {
        return Err("derisk greeter needs the session's command after `--`".into());
    }
    if std::env::var_os("GREETD_SOCK").is_none() {
        return Err("GREETD_SOCK is not set; derisk greeter runs under greetd".into());
    }
    bare::flow("greeter", &options.to_args(), &[], None, None)
}
