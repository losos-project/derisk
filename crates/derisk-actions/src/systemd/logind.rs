//! What the desktop asks logind and tells it.

use super::run;

/// `busctl` arguments that ask logind whether this machine can hibernate.
pub fn can_hibernate_argv() -> Vec<String> {
    [
        "busctl",
        "--system",
        "call",
        "org.freedesktop.login1",
        "/org/freedesktop/login1",
        "org.freedesktop.login1.Manager",
        "CanHibernate",
    ]
    .map(str::to_owned)
    .to_vec()
}

/// Whether logind's answer to a `Can*` call, as `busctl` prints it (such as
/// `s "yes"`), means the operation can be asked for. `challenge` can: polkit
/// asks the person first. `no` and `na` cannot.
#[must_use]
pub fn parse_can(output: &str) -> bool {
    let answer = output
        .trim()
        .strip_prefix("s ")
        .map(|a| a.trim_matches('"'));
    matches!(answer, Some("yes" | "challenge"))
}

/// Whether the machine can hibernate now. logind says no unless there is a
/// swap device a resume can find and room in it for what is in memory, so
/// the answer changes as memory fills.
#[must_use]
pub fn can_hibernate() -> bool {
    run(&can_hibernate_argv())
        .ok()
        .filter(|o| o.status.success())
        .is_some_and(|o| parse_can(&String::from_utf8_lossy(&o.stdout)))
}

/// `busctl` arguments that ask logind for the object path of session `id`.
pub fn session_path_argv(id: &str) -> Vec<String> {
    [
        "busctl",
        "--system",
        "call",
        "org.freedesktop.login1",
        "/org/freedesktop/login1",
        "org.freedesktop.login1.Manager",
        "GetSession",
        "s",
        id,
    ]
    .map(str::to_owned)
    .to_vec()
}

/// The object path in `busctl call` output such as
/// `o "/org/freedesktop/login1/session/_32"`.
#[must_use]
pub fn parse_object_path(output: &str) -> Option<String> {
    let path = output.trim().strip_prefix("o ")?.trim().trim_matches('"');
    path.starts_with('/').then(|| path.to_owned())
}

/// Looks up the object path of session `id`.
#[must_use]
pub fn session_path(id: &str) -> Option<String> {
    let output = run(&session_path_argv(id)).ok()?;
    if !output.status.success() {
        return None;
    }
    parse_object_path(&String::from_utf8_lossy(&output.stdout))
}

/// `busctl` arguments that wait for logind's `Lock` signal on the session at
/// `path` and exit when it arrives. logind sends it for `loginctl
/// lock-session`, `loginctl lock-sessions` and anything else that asks for
/// the session to be locked.
pub fn lock_signal_argv(path: &str) -> Vec<String> {
    [
        "busctl",
        "--system",
        "wait",
        "org.freedesktop.login1",
        path,
        "org.freedesktop.login1.Session",
        "Lock",
    ]
    .map(str::to_owned)
    .to_vec()
}

/// `busctl` arguments that tell logind whether the session at `path` is
/// locked, which `loginctl show-session -p LockedHint` and logind's idle
/// handling read.
pub fn locked_hint_argv(path: &str, locked: bool) -> Vec<String> {
    [
        "busctl",
        "--system",
        "call",
        "org.freedesktop.login1",
        path,
        "org.freedesktop.login1.Session",
        "SetLockedHint",
        "b",
        if locked { "true" } else { "false" },
    ]
    .map(str::to_owned)
    .to_vec()
}
