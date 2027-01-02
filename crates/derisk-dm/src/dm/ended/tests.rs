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
    assert_eq!(Ended::already(pid), None);
    drop(running.stdin.take());
    Ended::wait(pid);
    // Reaped by the wait, so there is nothing left to ask about.
    assert_eq!(Ended::already(pid), Some(Ended::Otherwise));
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
    Ended::wait(pid);
    assert_eq!(Ended::already(pid), Some(Ended::Otherwise));
    let (_polled, pid) = child("kill -40 $$");
    while Ended::already(pid).is_none() {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

#[test]
fn a_crash_is_told_from_an_end() {
    let ended = |script| {
        let (_child, pid) = child(script);
        Ended::wait(pid)
    };
    assert_eq!(ended("kill -ABRT $$"), Ended::Crashed);
    assert_eq!(ended("kill -SEGV $$"), Ended::Crashed);
    assert_eq!(ended("kill -TERM $$"), Ended::Otherwise);
    assert_eq!(ended("exit 1"), Ended::Otherwise);
    // Through a program that waits for it, as LosOS Desktop's does.
    assert_eq!(ended("sh -c 'kill -SEGV $$'; exit $?"), Ended::Crashed);
    assert_eq!(ended("exit 143"), Ended::Otherwise);
    // As the worker passes it on.
    assert_eq!(ended("exit 86"), Ended::Crashed);
}
