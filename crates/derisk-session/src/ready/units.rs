//! The units the apps that wait run in.

use std::time::Instant;

use derisk_actions::systemd;
use derisk_services::ready::Waiting;
use tracing::{debug, warn};

use super::{Most, Session};

impl Session {
    /// Opens the next app ahead of time, if one is to be.
    pub(super) fn ready_next(&mut self, now: Instant) {
        let open = |app: &str| {
            let mut windows = self.shell.window_ids();
            windows.any(|w| {
                self.shell
                    .window_label(w)
                    .is_some_and(|(id, _)| app.strip_suffix(".desktop") == Some(id))
            })
        };
        let apps = self.ready.used.apps().take(Most::Apps as usize);
        let apps = apps.filter(|app| !open(app));
        let Some(app) = self.ready.list.next(apps, now).map(str::to_owned) else {
            return;
        };
        let Some(launcher) = self.launcher(&app) else {
            self.ready.list.gave_up(&app, now);
            return;
        };
        self.launches += 1;
        let instance = systemd::instance(self.launches);
        let Some(mut argv) = systemd::launch_command_argv(&app, instance, launcher.argv()) else {
            return;
        };
        let display = format!("WAYLAND_DISPLAY={}", self.wayland_display);
        let theme = self.theme_env.iter().map(|(k, v)| format!("{k}={v}"));
        let environment = theme.chain([display]).map(|v| format!("--setenv={v}"));
        // Frozen, it cannot answer when it is to stop with the session.
        let own = [
            format!("--property=PartOf={}", systemd::SESSION_TARGET),
            "--property=TimeoutStopSec=5".to_owned(),
        ];
        let split = argv.iter().position(|a| a == "--").unwrap_or(argv.len());
        argv.splice(split..split, environment.chain(own));
        self.ready
            .list
            .started(&app, systemd::app_unit(&app, instance), now);
        Self::run_aside(argv);
    }

    /// Ends an app that waited: let go first, so that it can end by itself.
    pub(super) fn end(waiting: Waiting) {
        if let Some(process) = waiting.process {
            let _ = Self::let_go(process);
        }
        let stop = ["systemctl", "--user", "--no-block", "stop", "--"].map(str::to_owned);
        Self::run_aside(stop.into_iter().chain([waiting.unit]).collect());
    }

    /// Runs a command without the desktop waiting for it.
    fn run_aside(argv: Vec<String>) {
        std::thread::spawn(move || match systemd::run(&argv) {
            Ok(out) if out.status.success() => {}
            Ok(out) => debug!("{}", String::from_utf8_lossy(&out.stderr).trim()),
            Err(e) => warn!("cannot run {}: {e}", argv[0]),
        });
    }
}
