//! One round of the display manager: a login, and the session it starts.

use std::{
    fs,
    os::unix::{fs::OpenOptionsExt, net::UnixListener},
};

use derisk_setup::Task;
use derisk_setup::password_age::PasswordAge;
use tracing::{error, info};

use super::{
    Options, Result,
    account::{Account, account},
    greet::greet,
    runtime_dir::RuntimeDir,
    session::spawn_session,
    ticket::first_login,
    vt::Console,
};
use crate::pam::Pam;

/// Who is in the middle of logging in, and what to start for them.
pub(super) struct Pending {
    pub(super) pam: Pam,
    pub(super) username: String,
    pub(super) start: Option<(Vec<String>, Vec<String>)>,
}

/// A session that is running, on its own VT.
pub(super) struct Live {
    /// The worker process holding its PAM handle; it exits with the session.
    pub(super) worker: libc::pid_t,
    pub(super) vt: u32,
    /// Whose it is, to tell their switch requests from anyone else's.
    pub(super) uid: libc::uid_t,
}

/// One login on a free VT, by the greeter or (on the `first` round, with
/// nobody logged in) by first-boot setup's ticket, and the session it
/// started, if any, with the VT it used.
pub(super) fn round(
    options: &Options,
    greeter: &Account,
    first: bool,
    switch: &UnixListener,
    sessions: &[Live],
) -> Result<(Option<Live>, u32)> {
    let runtime = RuntimeDir::new(&options.runtime_dir);
    runtime.nothing_on_screen();
    let vt = Console::free(options.vt).ok_or("every VT is in use")?;
    // Held open until the session on it has its own: logind starts a
    // getty on a VT that comes to the front with nobody on it, unless
    // something has it open.
    // O_NOCTTY: the daemon must not make it its own controlling terminal,
    // which the session's worker takes.
    let _held = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(libc::O_NOCTTY)
        .open(format!("/dev/tty{vt}"));
    Console::activate(vt);
    let pending = match first.then(|| first_login(options, vt)).flatten() {
        Some(pending) => Some(pending),
        None => greet(options, greeter, vt, switch, sessions)?,
    };
    let Some(Pending {
        pam,
        username,
        start: Some((cmd, mut env)),
    }) = pending
    else {
        runtime.nothing_on_screen();
        return Ok((None, vt));
    };
    let Some(user) = account(&username) else {
        return Err("an authenticated user has no account".into());
    };
    // Whose session it is goes to logind, which records it with the session;
    // the log says only that one started, since the name came from the
    // greeter's text field.
    info!(vt, "starting a session");
    apply_password_age(&username);
    env.extend(runtime.drawing());
    let worker = spawn_session(pam, &user, vt, "user", &cmd, &env, true)?;
    runtime.on_screen(worker);
    Ok((
        Some(Live {
            worker,
            vt,
            uid: user.uid,
        }),
        vt,
    ))
}

/// Brings `user`'s homed record up to the system's password age, now that
/// logging in activated their home and a change can be written into it.
/// Only root may change those fields, so this is where an account made
/// before the policy (or under an older one) gets it. A failure is logged and
/// the login goes on: the policy is a reminder schedule, not a lock.
fn apply_password_age(user: &str) {
    let age = PasswordAge::system();
    let record = std::process::Command::new("homectl")
        .args(["inspect", user, "--json=short", "--no-pager"])
        .stderr(std::process::Stdio::null())
        .output()
        .ok()
        .and_then(|out| serde_json::from_slice(&out.stdout).ok())
        .unwrap_or(serde_json::Value::Null);
    let Some(mut argv) = age.update_argv(user, &record) else {
        return;
    };
    // homed can still want the user's password to rewrite the record, and
    // homectl then asks a password agent with no time limit whatever
    // --no-ask-password says. Nothing answers on this seat, so the session
    // would never start: the question is cancelled, and that account goes
    // without the policy rather than without its session.
    argv.push("--no-ask-password".into());
    let task = Task {
        label: "Password age",
        argv,
        env: Vec::new(),
    };
    match derisk_setup::apply::execute(&task) {
        Ok(()) => info!("applied the password age policy"),
        Err(reason) => error!("homectl update for the password age policy failed: {reason}"),
    }
}
