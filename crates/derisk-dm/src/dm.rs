//! `derisk display-manager`: the display manager, with the lock screen as its
//! greeter.
//!
//! It runs as root from a system service, one per seat, and does only what
//! needs root: PAM and starting sessions. It draws nothing. Each round it
//!
//! 1. starts the greeter (`derisk greeter`) as an unprivileged user, in a
//!    logind session of class `greeter` on a free VT, where it takes the
//!    display and input devices from logind;
//! 2. serves greetd's protocol to it over a socket only that user can open
//!    (`$GREETD_SOCK`), running `pam_authenticate` for whoever it names and
//!    relaying PAM's prompts as the conversation;
//! 3. once the greeter asked to start a session for an authenticated user and
//!    exited, opens that user's PAM session (`pam_systemd` registers it with
//!    logind; `pam_systemd_home` unlocks a homed home area) and runs the
//!    session command as the user, on the VT the greeter had.
//!
//! Several people can be logged in at once, each session on a VT of its
//! own. The next round starts when the screen needs a login screen: nobody
//! is logged in, the session on the screen ended, or the person at it asked
//! to switch user (`derisk session` connects to [`SWITCH_SOCKET`] after
//! locking itself). Picking someone already logged in on the login screen
//! goes back to their session, which the greeter asks logind for itself, and
//! the round ends without a login.
//!
//! The round after first-boot setup skips 1 and 2: setup leaves a ticket with
//! the account it just made ([`crate::first_login`]), and the display manager
//! authenticates that user with it and starts the session the greeter would
//! have, so the first login goes straight to the desktop.
//!
//! The greeter is the same program greetd would run, so the code that draws
//! the login screen and the lock screen stays shared and unprivileged, and the
//! root half stays small enough to read.
//!
//! What is on the screen, a login screen that connected or a session, is
//! named in the runtime directory's `on-screen` file ([`RuntimeDir`]).
//! Readiness (`READY=1`) comes before the first login screen and does not
//! wait for one: a PC with no monitor never gets one.
//!
//! The daemon starts no thread that outlives a call, and `derisk_linux::fork`
//! checks that none is left, so forking is safe; each session runs in a
//! worker process that holds its PAM handle open while the session lives,
//! the way login(1) and every other display manager do. Between rounds it
//! looks for ended sessions and switch requests a few times a second.
//!
//! [`SWITCH_SOCKET`]: switch::SWITCH_SOCKET

mod account;
mod ended;
mod greet;
mod round;
mod runtime_dir;
mod session;
mod switch;
mod ticket;
mod vt;
mod worker;

use std::{path::PathBuf, time::Duration};

use account::account;
use derisk_actions::systemd;
use ended::Ended;
use nix::unistd::geteuid;
use round::{Live, round};
use runtime_dir::RuntimeDir;
use switch::{listen_for_switches, switch_requested};
use tracing::{error, info};
use vt::Console;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

/// How the display manager was configured.
#[derive(Debug)]
pub struct Options {
    /// The first VT the greeter and sessions run on; more sessions take the
    /// free VTs after it.
    pub vt: u32,
    /// The unprivileged user the greeter runs as.
    pub greeter_user: String,
    /// The PAM service for the greeter's own session (no authentication;
    /// account and session only, so logind registers it).
    pub greeter_service: String,
    /// The PAM service users log in with.
    pub service: String,
    /// The greeter's command line.
    pub greeter: Vec<String>,
    /// Where the greeter's socket goes.
    pub runtime_dir: PathBuf,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            vt: 1,
            greeter_user: "derisk-greeter".into(),
            greeter_service: "derisk-greeter".into(),
            service: "derisk-login".into(),
            greeter: Vec::new(),
            runtime_dir: PathBuf::from("/run/derisk-dm"),
        }
    }
}

/// Runs the display manager until it is stopped.
///
/// # Errors
/// When it has no greeter to run, is not root, or cannot listen for switch requests.
pub fn run(options: &Options) -> Result {
    if options.greeter.is_empty() {
        return Err("derisk display-manager needs the greeter's command after `--`".into());
    }
    if !geteuid().is_root() {
        return Err("derisk display-manager must run as root".into());
    }
    let greeter = account(&options.greeter_user)
        .ok_or_else(|| format!("no greeter user {}", options.greeter_user))?;
    let switch = listen_for_switches(&options.runtime_dir)?;
    systemd::notify_ready("derisk display manager running");
    let mut sessions: Vec<Live> = Vec::new();
    let mut greet = true;
    loop {
        let active = Console::active();
        sessions.retain(|session| {
            let Some(ended) = Ended::already(session.worker) else {
                return true;
            };
            RuntimeDir::new(&options.runtime_dir).ended(ended);
            info!("a session ended");
            // The one on the screen leaves it dark: the login screen comes
            // back. One ending on another VT changes nothing on this one.
            greet |= active.is_none_or(|vt| vt == session.vt);
            false
        });
        greet |= sessions.is_empty();
        greet |= switch_requested(&switch, &sessions, active);
        if !greet {
            std::thread::sleep(Duration::from_millis(200));
            continue;
        }
        greet = false;
        match round(options, &greeter, sessions.is_empty(), &switch, &sessions) {
            Ok((Some(session), _)) => sessions.push(session),
            // The greeter went back to someone's running session, or
            // stopped with nobody logged in; if its VT is still the one on
            // the screen, it is blank and needs a login screen again.
            Ok((None, vt)) => greet = Console::still_active(vt),
            Err(e) => {
                error!("{e}");
                greet = true;
                // Don't spin if something is persistently broken.
                std::thread::sleep(Duration::from_secs(2));
            }
        }
        // A request made while the login screen was up asked for what was
        // already shown.
        let _ = switch_requested(&switch, &[], None);
    }
}
