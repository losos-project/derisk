//! Carrying out what an action asks of the host.

use derisk_actions::{
    action::{Action, Effect},
    systemd::SessionOp,
};
use derisk_app_menus::Order;
use derisk_ipc::ipc;
use derisk_shell::{notification_stack::centre, palette, widgets};
use mcsapi::WindowId;
use mcsapi_compositor::Command;
use serde_json::Value;
use tracing::{info, warn};

use super::{agent_socket::SHELL, session::Session};
use derisk_services::power;

impl Session {
    /// Applies actions from any source and carries out their effects.
    pub(super) fn dispatch(&mut self, actions: Vec<Action>) {
        if actions.is_empty() {
            return;
        }
        let outcome = self.shell.run(actions);
        // Actions before a failure stay applied, so their effects still run.
        self.perform(outcome.effects);
        if let Err(e) = outcome.result {
            info!("action failed: {e}");
        }
        self.palette_opened();
    }

    pub(super) fn perform(&mut self, effects: Vec<Effect>) {
        for effect in effects {
            match &effect {
                Effect::Report { problem, window } => {
                    self.open_report(problem.clone(), window.and_then(WindowId::new));
                }
                Effect::Launch { app } => self.launch(app),
                Effect::LaunchAction { app, id } => self.launch_action(app, id),
                Effect::OpenIn { app, path } => self.open_in(app, path),
                Effect::Close { window } => {
                    if let Some(id) = WindowId::new(*window) {
                        self.commands.push(Command::Close(id));
                    }
                }
                Effect::Session {
                    op: SessionOp::PowerOff | SessionOp::Reboot | SessionOp::Logout,
                } if !self.ui.has_shut() && !self.lock.is_locked() => {
                    // The screen shuts into the boot screen's line first
                    // (see `tick`); the lock screen has no shell to shut.
                    self.ui.shut_down();
                    self.ending.push(effect);
                }
                Effect::Session { .. }
                | Effect::RestartUnit { .. }
                | Effect::ResetFailed { .. } => self.run_on_system(&effect),
                Effect::Back { .. } => self.press_back(),
                Effect::TutorialSeen => self.tour.remember(),
                Effect::Screenshot => {
                    let request = self.capture();
                    self.pictures.0.push(request);
                }
                Effect::Open { path } => self.open_path(&effect, path),
                Effect::MenuActivated { window, item } => {
                    self.menu_pick(&effect, *window, item);
                }
                Effect::WidgetActivated { id, item } => {
                    let owner = self.shell.widgets.recipient(id, item);
                    if owner == Some(SHELL) {
                        self.machines_pressed(item);
                    } else {
                        self.tell_owner(owner, &effect, &widgets::widget_event(id, item));
                    }
                }
                Effect::PaletteCommand { source, command } => {
                    let owner = self.shell.palette_sources.recipient(source);
                    if owner == Some(SHELL) {
                        self.own_command(source, command);
                    } else {
                        self.tell_owner(owner, &effect, &palette::event(source, command));
                    }
                }
                Effect::TrayActivated { id, item } => self.tray_pick(&effect, id, item.as_ref()),
            }
        }
    }

    /// A pick goes back to the app or the agent connection that has the
    /// menus. Menus of neither have nobody to tell.
    fn menu_pick(&mut self, effect: &Effect, window: u64, item: &str) {
        if self.shell.menus.is_apps(window, item)
            && let Some(window) = WindowId::new(window)
        {
            self.commands.push(Command::PickMenuItem {
                window,
                item: item.to_owned(),
            });
            return;
        }
        if self.shell.menus.is_on_bus(window) && self.shell.menus.has(window, item) {
            let item = item.to_owned();
            self.tell_app_menus(Order::Pick { window, item });
            return;
        }
        let owner = self.shell.menus.recipient(window, item);
        self.tell_owner(owner, effect, &ipc::menu_event(window, item));
    }

    /// Sends `event` to the agent connection `owner`, which registered what the
    /// person used. With no such connection, `effect` is only logged.
    fn tell_owner(&self, owner: Option<u64>, effect: &Effect, event: &Value) {
        if let Some(events) = owner.and_then(|conn| self.listeners.get(&conn)) {
            let _ = events.send(event.to_string());
        } else {
            Self::log_effect(effect);
        }
    }

    pub(super) fn log_effect(effect: &Effect) {
        info!("{}", serde_json::to_string(effect).unwrap_or_default());
    }

    /// Runs `command` from a palette row of the shell's own `source`: the
    /// notifications, the power modes or the machines.
    fn own_command(&mut self, source: &str, command: &Value) {
        if source == centre::Order::source() {
            self.notification_order(command);
            return;
        }
        if source == power::SOURCE {
            if let Some(profile) = power::picked(command) {
                self.power_modes.start(Some(profile.to_owned()));
            } else {
                warn!(%command, "no such power mode");
            }
            return;
        }
        let text = |key: &str| command[key].as_str().unwrap_or_default();
        let app = command["app"].as_str();
        if !self
            .machines
            .as_mut()
            .is_some_and(|m| m.act(text("op"), text("machine"), app))
        {
            warn!(%command, "no such machine or command");
        }
    }
}
