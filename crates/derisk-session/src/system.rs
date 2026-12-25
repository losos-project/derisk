//! Effects that run something on the system.

use derisk_actions::{
    action::Effect,
    systemd::{self, SessionOp},
};
use tracing::{info, warn};

use super::session::Session;

impl Session {
    /// Runs a session operation, or acts on a systemd unit.
    pub(super) fn run_on_system(&mut self, effect: &Effect) {
        // Lock at once rather than waiting for logind's signal
        // to come back, and without --execute too.
        if matches!(
            effect,
            Effect::Session {
                op: SessionOp::Lock | SessionOp::SwitchUser
            }
        ) {
            self.lock_screen();
        }
        if self.execute {
            self.launches += 1;
            let session = self.session_id.as_deref();
            let instance = systemd::instance(self.launches);
            if let Some(argv) = systemd::effect_argv(effect, instance, session) {
                let ran = systemd::run(&argv);
                if let Effect::Session { op } = effect {
                    self.tell_refused(*op, ran);
                }
            }
            if matches!(
                effect,
                Effect::Session {
                    op: SessionOp::SwitchUser
                }
            ) {
                switch_user();
            }
        } else {
            info!(
                "not executing {} (run with --execute)",
                serde_json::to_string(effect).unwrap_or_default()
            );
        }
    }

    /// Opens a file or an address in its app.
    pub(super) fn open_path(&mut self, effect: &Effect, path: &str) {
        if self.execute {
            self.launches += 1;
            let session = self.session_id.as_deref();
            let instance = systemd::instance(self.launches);
            if let Some(mut argv) = systemd::effect_argv(effect, instance, session) {
                let split = argv.iter().position(|a| a == "--").unwrap_or(argv.len());
                argv.insert(
                    split,
                    format!("--setenv=WAYLAND_DISPLAY={}", self.wayland_display),
                );
                let _ = systemd::run(&argv);
            }
        } else if let Err(e) = std::process::Command::new("xdg-open")
            .arg(path)
            .env("WAYLAND_DISPLAY", &self.wayland_display)
            .envs(self.theme_env.iter().map(|(k, v)| (k, v)))
            .spawn()
        {
            warn!("xdg-open {path}: {e}");
        }
    }
}

/// Asks the display manager for the login screen, so someone else can log
/// in while this session keeps running behind its lock screen.
fn switch_user() {
    match systemd::request_switch_user() {
        Ok(()) => info!("asked for the login screen"),
        Err(e) => warn!("cannot ask the display manager to switch user: {e}"),
    }
}
