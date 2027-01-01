//! Starting a session in a worker process, and waiting for it.

use std::{ffi::CString, path::Path};

use derisk_linux::fork;
use nix::{
    errno::Errno,
    sys::wait::{WaitPidFlag, WaitStatus, waitpid},
    unistd::Pid,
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
    pam.set_tty(&format!("tty{vt}"))?;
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
    // The language, read each time: this program has the one it started in,
    // and PAM gives a session none.
    for pair in derisk_install::locale::SavedLocale::read().environment() {
        pam.putenv(pair)?;
    }
    let argv: Vec<CString> = shell_argv(cmd)?;
    // A PAM module or a homectl run may have left a thread that is just
    // ending; fork waits for it, and refuses one that stays.
    let (worker, pam) = fork(pam, |pam| {
        session_worker(pam, user, vt, &argv, env, authenticated)
    })?;
    pam.forget();
    Ok(worker.as_raw())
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
    // An error counts as exited: there is no such child any more, or it was
    // reaped just now and nix has no name for the signal that ended it.
    waitpid(Pid::from_raw(pid), Some(WaitPidFlag::WNOHANG)) != Ok(WaitStatus::StillAlive)
}

/// Waits for `pid` to exit.
pub(super) fn wait(pid: libc::pid_t) {
    while waitpid(Pid::from_raw(pid), None) == Err(Errno::EINTR) {}
}

#[cfg(test)]
mod tests {
    use std::process::{Command, Stdio};

    use super::*;

    /// A shell running `script` until its stdin closes or it ends by itself.
    fn child(script: &str) -> (std::process::Child, libc::pid_t) {
        let child = Command::new("/bin/sh")
            .args(["-c", script])
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        let pid = child.id().try_into().unwrap();
        (child, pid)
    }

    #[test]
    fn a_running_worker_has_not_exited() {
        let (mut running, pid) = child("read line");
        assert!(!exited(pid));
        drop(running.stdin.take());
        wait(pid);
        // Reaped by the wait, so there is nothing left to ask about.
        assert!(exited(pid));
        assert_eq!(
            waitpid(Pid::from_raw(pid), None),
            Err(Errno::ECHILD),
            "the worker is still there to be reaped"
        );
    }

    #[test]
    fn a_worker_a_real_time_signal_ended_has_exited() {
        // nix has no name for signal 40 and reports it as an error.
        let (_waited, pid) = child("kill -40 $$");
        wait(pid);
        assert!(exited(pid));
        let (_polled, pid) = child("kill -40 $$");
        while !exited(pid) {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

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
