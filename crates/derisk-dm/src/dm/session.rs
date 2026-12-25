//! Starting a session in a worker process, and waiting for it.

use std::{
    ffi::CString,
    io::{self, ErrorKind},
    path::Path,
};

use super::{Result, account::Account, worker::session_worker};
use crate::pam::Pam;

/// Opens `pam`'s session for `user` on `vt` and runs `cmd` as them, in a
/// worker process that closes the session when the command exits. Returns
/// the worker's PID. `authenticated` sessions establish credentials (the
/// greeter's has none to establish).
pub(super) fn spawn_session(
    mut pam: Pam,
    user: &Account,
    vt: u32,
    class: &str,
    cmd: &[String],
    env: &[String],
    authenticated: bool,
) -> Result<libc::pid_t> {
    pam.set_tty(vt)?;
    for pair in [
        "XDG_SEAT=seat0".to_owned(),
        format!("XDG_VTNR={vt}"),
        format!("XDG_SESSION_CLASS={class}"),
        "XDG_SESSION_TYPE=wayland".to_owned(),
    ] {
        pam.putenv(&pair)?;
    }
    // Session type and desktop come from the greeter for a user session.
    for pair in env {
        if pair.starts_with("XDG_SESSION_TYPE=") || pair.starts_with("XDG_SESSION_DESKTOP=") {
            pam.putenv(pair)?;
        }
    }
    // The keyboard layout first-boot setup or localectl saved: a Wayland
    // compositor has no X server to read localed's file, so the login
    // screen and the session get it as xkbcommon's defaults.
    let keyboard = derisk_install::locale::saved_keyboard(Path::new(
        derisk_install::locale::X11_KEYBOARD_CONF,
    ));
    for pair in derisk_install::locale::xkb_environment(&keyboard) {
        pam.putenv(&pair)?;
    }
    let argv: Vec<CString> = shell_argv(cmd)?;
    // SAFETY: the daemon is single-threaded, so the child may allocate.
    match unsafe { libc::fork() } {
        -1 => Err(io::Error::last_os_error().into()),
        0 => {
            let code = session_worker(pam, user, vt, &argv, env, authenticated);
            // SAFETY: leaves without running the parent's destructors twice.
            unsafe { libc::_exit(code) }
        }
        pid => {
            pam.forget();
            Ok(pid)
        }
    }
}

/// The command, run through `sh` so /etc/profile sets up PATH and the rest
/// of a login environment first, as greetd and login(1) do.
fn shell_argv(cmd: &[String]) -> Result<Vec<CString>> {
    let script = "[ -f /etc/profile ] && . /etc/profile; exec \"$@\"";
    ["/bin/sh", "-c", script, "sh"]
        .into_iter()
        .map(str::to_owned)
        .chain(cmd.iter().cloned())
        .map(|a| CString::new(a).map_err(Into::into))
        .collect()
}

/// Whether `pid` has exited, reaping it if so.
pub(super) fn exited(pid: libc::pid_t) -> bool {
    let mut status = 0;
    // SAFETY: waitpid on our own child.
    let r = unsafe { libc::waitpid(pid, &raw mut status, libc::WNOHANG) };
    r == pid || r == -1
}

/// Waits for `pid` to exit.
pub(super) fn wait(pid: libc::pid_t) {
    let mut status = 0;
    loop {
        // SAFETY: waitpid on our own child.
        let r = unsafe { libc::waitpid(pid, &raw mut status, 0) };
        if r == pid || (r == -1 && io::Error::last_os_error().kind() != ErrorKind::Interrupted) {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_runs_after_the_profile() {
        let argv = shell_argv(&["derisk".into(), "greeter".into()]).unwrap();
        let argv: Vec<_> = argv.iter().map(|a| a.to_str().unwrap()).collect();
        assert_eq!(argv[0], "/bin/sh");
        assert_eq!(argv[1], "-c");
        assert!(argv[2].ends_with("exec \"$@\""));
        assert_eq!(&argv[3..], ["sh", "derisk", "greeter"]);
    }
}
