//! The worker process that holds a session's PAM handle while it lives.

use std::{
    ffi::{CString, c_char, c_int},
    ptr,
};

use tracing::error;

use super::{
    account::Account,
    pam_session::{
        PAM_DELETE_CRED, PAM_ESTABLISH_CRED, pam_close_session, pam_open_session, pam_setcred,
    },
    session::wait,
};
use crate::pam::{self, Pam};

pub(super) fn session_worker(
    mut pam: Pam,
    user: &Account,
    vt: u32,
    argv: &[CString],
    env: &[String],
    authenticated: bool,
) -> c_int {
    // A new session with the VT as its controlling terminal, so logind sees
    // the session on that VT and the kernel delivers its signals.
    // SAFETY: plain syscalls on descriptors this process owns.
    unsafe {
        libc::setsid();
        let tty = CString::new(format!("/dev/tty{vt}")).unwrap_or_default();
        let fd = libc::open(tty.as_ptr(), libc::O_RDWR | libc::O_NOCTTY);
        if fd >= 0 {
            libc::ioctl(fd, libc::TIOCSCTTY, 1);
            libc::dup2(fd, 0);
            if fd > 2 {
                libc::close(fd);
            }
        }
    }
    if !authenticated {
        // SAFETY: valid handle.
        let status = unsafe { pam::pam_acct_mgmt(pam.handle, 0) };
        if let Err(e) = pam.check("pam_acct_mgmt", status) {
            error!("{e}");
            return 1;
        }
    }
    // Credentials come from authenticating, which the greeter never does:
    // its service's auth stack is free to refuse everything.
    if authenticated {
        // SAFETY: valid handle.
        let status = unsafe { pam_setcred(pam.handle, PAM_ESTABLISH_CRED) };
        if let Err(e) = pam.check("pam_setcred", status) {
            error!("{e}");
            return 1;
        }
    }
    // SAFETY: valid handle.
    let status = unsafe { pam_open_session(pam.handle, 0) };
    if let Err(e) = pam.check("pam_open_session", status) {
        error!("{e}");
        if authenticated {
            // SAFETY: valid handle.
            unsafe { pam_setcred(pam.handle, PAM_DELETE_CRED) };
        }
        return 1;
    }
    let mut envp = pam.env();
    let set = |envp: &mut Vec<CString>, pair: String| {
        let key = pair.split('=').next().unwrap_or_default().to_owned() + "=";
        envp.retain(|e| !e.to_bytes().starts_with(key.as_bytes()));
        if let Ok(pair) = CString::new(pair) {
            envp.push(pair);
        }
    };
    let name = user.name.to_string_lossy().into_owned();
    let home = user.home.to_string_lossy().into_owned();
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

    // SAFETY: still single-threaded after the first fork.
    let child = unsafe { libc::fork() };
    if child == 0 {
        // SAFETY: dropping privileges for good, then exec; only _exit on
        // failure, never return into the worker's code.
        unsafe {
            if libc::initgroups(user.name.as_ptr(), user.gid) != 0
                || libc::setgid(user.gid) != 0
                || libc::setuid(user.uid) != 0
                || libc::setuid(0) == 0
            {
                libc::_exit(126);
            }
            if libc::chdir(user.home.as_ptr()) != 0 {
                libc::chdir(c"/".as_ptr());
            }
            let mut arguments: Vec<*const c_char> = argv.iter().map(|a| a.as_ptr()).collect();
            arguments.push(ptr::null());
            let mut environment: Vec<*const c_char> = envp.iter().map(|e| e.as_ptr()).collect();
            environment.push(ptr::null());
            libc::execve(arguments[0], arguments.as_ptr(), environment.as_ptr());
            libc::_exit(127);
        }
    }
    if child > 0 {
        wait(child);
    } else {
        error!("fork for the session failed");
    }
    // SAFETY: valid handle; close what was opened above.
    unsafe {
        let status = pam_close_session(pam.handle, 0);
        if authenticated {
            pam_setcred(pam.handle, PAM_DELETE_CRED);
        }
        pam.status = status;
    }
    0
}
