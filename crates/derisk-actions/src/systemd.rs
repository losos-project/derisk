//! Deep systemd integration, without linking libsystemd.
//!
//! - **Apps as units**: every launch becomes a transient
//!   `app-derisk-<AppID>@<instance>.service` in `app-graphical.slice`, named per
//!   the XDG/systemd app-unit convention, so each app gets its own cgroup,
//!   resource accounting, journal stream and clean shutdown.
//! - **Focus-aware resources**: the focused app's unit gets higher CPU and IO
//!   weight; the previously focused unit returns to the default.
//! - **Service manager protocol**: `sd_notify` readiness, status and watchdog
//!   keep-alives; `LISTEN_FDS` socket activation for the agent socket.
//! - **journald**: structured native-protocol logging with a stderr fallback.
//! - **Session**: environment import into the user manager, the
//!   `derisk-session.target` lifecycle, logind lock/suspend/reboot/power-off,
//!   and failed-unit reporting for the overview.

mod fullscreen;
mod launch;
mod logind;
mod service_manager;
mod session;
mod units;

use std::{
    io,
    process::{Command, Output},
};

use crate::action::Effect;

pub use fullscreen::FullscreenTarget;
pub use launch::{
    APP_SLICE, LAUNCHER, app_unit, escape, instance, is_launchable, launch_argv,
    launch_command_argv,
};
pub use logind::{
    can_hibernate, can_hibernate_argv, lock_signal_argv, locked_hint_argv, parse_can,
    parse_object_path, session_path, session_path_argv,
};
pub use service_manager::{
    listen_fd, listen_fd_from, notify, notify_ready, notify_status, notify_stopping,
    notify_watchdog, watchdog_interval, watchdog_interval_from,
};
pub use session::{
    SESSION_TARGET, SWITCH_USER_SOCKET, SessionOp, request_switch_user, session_argv, session_id,
    session_start_argv, stop_headless_agent_argv,
};
pub use units::{
    DEFAULT_WEIGHT, FOCUS_WEIGHT, FocusBoost, failed_units, parse_failed_units, unit_from_cgroup,
    unit_of_pid,
};

/// Commands that run an effect through systemd, if it needs any.
///
/// `instance` makes launched unit names unique. Effects handled over Wayland
/// (closing windows, menu activation) return `None`.
pub fn effect_argv(
    effect: &Effect,
    instance: u64,
    session_id: Option<&str>,
) -> Option<Vec<String>> {
    match effect {
        Effect::Launch { app } => launch_argv(app, instance),
        Effect::Session { op } => Some(session_argv(*op, session_id)),
        // The shell only emits absolute paths and URLs with a scheme, so
        // the path cannot be read as an option.
        Effect::Open { path } => launch_argv("xdg-open", instance).map(|mut argv| {
            argv.push(path.clone());
            argv
        }),
        Effect::ResetFailed { unit } => Some(
            ["systemctl", "--user", "reset-failed", "--", unit.as_str()]
                .map(str::to_owned)
                .to_vec(),
        ),
        Effect::RestartUnit { unit } => Some(
            [
                "systemctl",
                "--user",
                "restart",
                "--no-block",
                "--",
                unit.as_str(),
            ]
            .map(str::to_owned)
            .to_vec(),
        ),
        // The host resolves the action's command from the app's .desktop
        // file and uses `launch_command_argv`; a file opens in a core app,
        // which the host draws itself.
        Effect::LaunchAction { .. }
        | Effect::OpenIn { .. }
        | Effect::Close { .. }
        | Effect::Back { .. }
        | Effect::MenuActivated { .. }
        | Effect::TrayActivated { .. }
        | Effect::WidgetActivated { .. }
        | Effect::PaletteCommand { .. }
        | Effect::Screenshot
        | Effect::Report { .. }
        | Effect::TutorialSeen => None,
    }
}

/// Runs a command without a shell, returning its output.
///
/// # Errors
/// When `argv` is empty or the program cannot be started.
pub fn run(argv: &[String]) -> io::Result<Output> {
    let (program, arguments) = argv
        .split_first()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "empty command"))?;
    Command::new(program).args(arguments).output()
}

// A hand-written journald client stood here: `log`, `journal_payload` and a
// `Priority` enum speaking the native protocol to /run/systemd/journal/socket.
// tracing-journald replaced it, so the shell logs through `tracing` like its
// libraries do and the binary picks journald or stderr in one place.
