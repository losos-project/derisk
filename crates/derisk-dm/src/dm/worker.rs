//! The worker process that holds a session's PAM transaction while it lives.

use std::{
    ffi::CString,
    os::fd::{AsRawFd, IntoRawFd},
};

use derisk_linux::{fork, take_controlling_terminal};
use nix::{
    fcntl::{OFlag, open},
    sys::stat::Mode,
    unistd::{Gid, Uid, chdir, dup2_stdin, execve, initgroups, setgid, setsid, setuid},
};
use tracing::error;

use super::{account::Account, ended::Ended};
use crate::pam::Pam;

/// Opens `pam`'s session for `user` on `vt`, runs `argv` in it as them, and
/// closes it when that exits. Returns the worker's exit status.
pub(super) fn session_worker(
    mut pam: Pam,
    user: &Account,
    vt: u32,
    argv: &[CString],
    env: &[String],
    authenticated: bool,
) -> i32 {
    take_terminal(vt);
    if !authenticated && let Err(e) = pam.check_account() {
        error!("{e}");
        return 1;
    }
    // Credentials come from authenticating, which the greeter never does:
    // its service's auth stack is free to refuse everything.
    if authenticated && let Err(e) = pam.establish_credentials() {
        error!("{e}");
        return 1;
    }
    if let Err(e) = pam.open_session() {
        error!("{e}");
        if authenticated {
            let _ = pam.delete_credentials();
        }
        return 1;
    }
    let program = Program {
        user,
        argv,
        envp: environment(&pam, user, env),
    };
    let ended = match fork((), |()| program.run()) {
        Ok((child, ())) => Ended::wait(child.as_raw()),
        Err(e) => {
            error!("fork for the session failed: {e}");
            Ended::Otherwise
        }
    };
    // Close what was opened above.
    let _ = pam.close_session();
    if authenticated {
        let _ = pam.delete_credentials();
    }
    ended.status()
}

/// Makes this process lead a new session with the VT as its controlling
/// terminal and its stdin, so logind sees the session on that VT and the
/// kernel delivers its signals.
fn take_terminal(vt: u32) {
    let _ = setsid();
    let path = format!("/dev/tty{vt}");
    let flags = OFlag::O_RDWR | OFlag::O_NOCTTY;
    let Ok(tty) = open(path.as_str(), flags, Mode::empty()) else {
        return;
    };
    let _ = take_controlling_terminal(&tty);
    let _ = dup2_stdin(&tty);
    if tty.as_raw_fd() <= 2 {
        // It took the place of a standard stream that was closed: it stays.
        let _ = tty.into_raw_fd();
    }
}

/// The session's environment: what PAM's modules built, then `env`, then who
/// the user is.
fn environment(pam: &Pam, user: &Account, env: &[String]) -> Vec<CString> {
    let mut envp = pam.environment();
    let set = |envp: &mut Vec<CString>, pair: String| {
        let key = pair.split('=').next().unwrap_or_default().to_owned() + "=";
        envp.retain(|e| !e.to_bytes().starts_with(key.as_bytes()));
        if let Ok(pair) = CString::new(pair) {
            envp.push(pair);
        }
    };
    let name = user.name.to_string_lossy();
    let home = user.home.to_string_lossy();
    for pair in env {
        set(&mut envp, pair.clone());
    }
    set(&mut envp, format!("HOME={home}"));
    set(&mut envp, format!("USER={name}"));
    set(&mut envp, format!("LOGNAME={name}"));
    if !envp.iter().any(|e| e.to_bytes().starts_with(b"PATH=")) {
        set(
            &mut envp,
            "PATH=/run/current-system/sw/bin:/usr/bin:/bin".into(),
        );
    }
    envp
}

/// The session's program, and who runs it.
struct Program<'a> {
    user: &'a Account,
    argv: &'a [CString],
    envp: Vec<CString>,
}

impl Program<'_> {
    /// Becomes the user for good, and then the program. Returns only when
    /// that failed, with the exit status: 126 when this is not the user, 127
    /// when the program did not start.
    fn run(&self) -> i32 {
        let (uid, gid) = (Uid::from_raw(self.user.uid), Gid::from_raw(self.user.gid));
        if initgroups(&self.user.name, gid).is_err()
            || setgid(gid).is_err()
            || setuid(uid).is_err()
            || setuid(Uid::from_raw(0)).is_ok()
        {
            return 126;
        }
        if chdir(self.user.home.as_c_str()).is_err() {
            let _ = chdir(c"/");
        }
        if let Some(path) = self.argv.first() {
            let _ = execve(path, self.argv, &self.envp);
        }
        127
    }
}
