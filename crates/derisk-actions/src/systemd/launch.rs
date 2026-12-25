//! Starting apps as transient units.

use std::fmt::Write;

/// The launcher component of app unit names.
pub const LAUNCHER: &str = "derisk";
/// The slice graphical apps run in.
pub const APP_SLICE: &str = "app-graphical.slice";

/// Escapes a string for use in a unit name, like `systemd-escape`.
#[must_use]
pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for (i, b) in s.bytes().enumerate() {
        match b {
            b'/' => out.push('-'),
            b'.' if i == 0 => out.push_str("\\x2e"),
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b':' | b'_' | b'.' => out.push(b as char),
            _ => {
                // Writing to a String cannot fail.
                let _ = write!(out, "\\x{b:02x}");
            }
        }
    }
    out
}

/// Whether `app` is a plain command name or desktop-file ID we will launch.
///
/// Paths, arguments and shell syntax are rejected so that agents can only
/// start installed applications, not arbitrary command lines.
#[must_use]
pub fn is_launchable(app: &str) -> bool {
    !app.is_empty()
        && app.len() <= 128
        && !app.starts_with(['-', '.'])
        && app
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'+'))
}

/// The instance part of a launch's unit name: this process's ID above its
/// count of launches. The count alone starts again at 1 with every desktop,
/// while the user's manager, and an app unit something in its cgroup keeps
/// up, can outlive one; systemd refuses a second unit of the same name, so
/// that app would not start again until the old unit went.
#[must_use]
pub fn instance(launches: u64) -> u64 {
    (u64::from(std::process::id()) << 20) | launches
}

/// The transient unit name for an app instance.
#[must_use]
pub fn app_unit(app: &str, instance: u64) -> String {
    format!(
        "app-{LAUNCHER}-{}@{instance:x}.service",
        escape(app.strip_suffix(".desktop").unwrap_or(app))
    )
}

/// `systemd-run` arguments that launch `app` as a transient user service.
///
/// A desktop-file ID (`foo.desktop`) runs the command `foo`. Returns `None`
/// for names rejected by [`is_launchable`].
#[must_use]
pub fn launch_argv(app: &str, instance: u64) -> Option<Vec<String>> {
    if !is_launchable(app) {
        return None;
    }
    let exec = app.strip_suffix(".desktop").unwrap_or(app);
    launch_command_argv(app, instance, &[exec.to_owned()])
}

/// `systemd-run` arguments that run `command` (already split, for example
/// from a `.desktop` file's `Exec`) as a transient user service for `app`.
///
/// Returns `None` if `app` is rejected by [`is_launchable`] or `command` is
/// empty.
pub fn launch_command_argv(app: &str, instance: u64, command: &[String]) -> Option<Vec<String>> {
    if !is_launchable(app) || command.is_empty() {
        return None;
    }
    let exec = app.strip_suffix(".desktop").unwrap_or(app);
    let mut argv: Vec<String> = [
        "systemd-run",
        "--user",
        "--no-block",
        "--collect",
        "--quiet",
        &format!("--unit={}", app_unit(app, instance)),
        &format!("--slice={APP_SLICE}"),
        "--property=Type=exec",
        "--property=ExitType=cgroup",
        &format!("--description={exec} (derisk)"),
        "--",
    ]
    .map(str::to_owned)
    .to_vec();
    argv.extend_from_slice(command);
    Some(argv)
}
