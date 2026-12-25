//! The shell `derisk agent` serves, and the effects it carries out.

use derisk_actions::{action::Effect, systemd};
use derisk_ipc::ipc;
use derisk_shell::shell::Shell;
use tracing::{info, warn};

use crate::cli::headless::refresh;

/// The headless shell plus effect execution.
pub(super) struct Host {
    pub(super) shell: Shell,
    pub(super) execute: bool,
    pub(super) launches: u64,
    pub(super) session_id: Option<String>,
}

impl Host {
    pub(super) fn handle(&mut self, line: &str) -> String {
        refresh(&mut self.shell);
        if self.execute && line.contains("\"state\"") {
            self.shell.failed_units = systemd::failed_units();
        }
        let (response, effects) = ipc::handle_line(&mut self.shell, line);
        for effect in effects {
            self.perform(&effect);
        }
        response
    }

    fn perform(&mut self, effect: &Effect) {
        // Headless stand-in for the compositor side.
        match effect {
            Effect::Launch { app } => {
                self.shell.map_window(app, app);
            }
            Effect::Close { window } => {
                if let Some(id) = mcsapi::WindowId::new(*window) {
                    let _ = self.shell.unmap_window(id);
                }
            }
            Effect::RestartUnit { unit } | Effect::ResetFailed { unit } => {
                self.shell.failed_units.retain(|u| u != unit);
            }
            _ => {}
        }
        if !self.execute {
            return;
        }
        self.launches += 1;
        let instance = systemd::instance(self.launches);
        if let Some(argv) = systemd::effect_argv(effect, instance, self.session_id.as_deref()) {
            let ok = systemd::run(&argv).is_ok_and(|o| o.status.success());
            let effect_json = serde_json::to_string(effect).unwrap_or_default();
            // The effect goes along as a field (DERISK_EFFECT in the
            // journal) so a failure can be matched to what asked for it.
            if ok {
                info!(derisk_effect = %effect_json, "ran {}", argv.join(" "));
            } else {
                warn!(derisk_effect = %effect_json, "failed {}", argv.join(" "));
            }
        }
    }
}
