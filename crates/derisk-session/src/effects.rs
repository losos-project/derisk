//! Carrying out what an action asks of the host.

use derisk_actions::{
    action::{Action, Effect},
    systemd::SessionOp,
};
use derisk_ipc::ipc;
use derisk_shell::{palette, widgets};
use mcsapi::WindowId;
use mcsapi_compositor::Command;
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
                Effect::TutorialSeen => {
                    if let Some(mark) = &self.tutorial_mark {
                        let written = mark
                            .parent()
                            .map_or(Ok(()), std::fs::create_dir_all)
                            .and_then(|()| std::fs::write(mark, ""));
                        if let Err(e) = written {
                            warn!(path = %mark.display(), error = %e, "cannot remember the tour was seen");
                        }
                    }
                }
                Effect::Screenshot => {
                    let request = self.capture();
                    self.pictures.0.push(request);
                }
                Effect::Open { path } => self.open_path(&effect, path),
                Effect::MenuActivated { window, item } => {
                    // A pick from menus a connection registered goes back to
                    // it; unowned menus have nobody to tell yet.
                    match self
                        .shell
                        .menus
                        .recipient(*window, item)
                        .and_then(|conn| self.listeners.get(&conn))
                    {
                        Some(events) => {
                            let _ = events.send(ipc::menu_event(*window, item).to_string());
                        }
                        None => info!("{}", serde_json::to_string(&effect).unwrap_or_default()),
                    }
                }
                Effect::WidgetActivated { id, item }
                    if self.shell.widgets.recipient(id, item) == Some(SHELL) =>
                {
                    self.machines_pressed(item);
                }
                Effect::WidgetActivated { id, item } => {
                    match self
                        .shell
                        .widgets
                        .recipient(id, item)
                        .and_then(|conn| self.listeners.get(&conn))
                    {
                        Some(events) => {
                            let _ = events.send(widgets::widget_event(id, item).to_string());
                        }
                        None => info!("{}", serde_json::to_string(&effect).unwrap_or_default()),
                    }
                }
                Effect::PaletteCommand { source, command }
                    if self.shell.palette_sources.recipient(source) == Some(SHELL)
                        && source == power::SOURCE =>
                {
                    match power::picked(command) {
                        Some(profile) => self.power_modes.start(Some(profile.to_owned())),
                        None => warn!(%command, "no such power mode"),
                    }
                }
                Effect::PaletteCommand { source, command }
                    if self.shell.palette_sources.recipient(source) == Some(SHELL) =>
                {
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
                Effect::PaletteCommand { source, command } => {
                    match self
                        .shell
                        .palette_sources
                        .recipient(source)
                        .and_then(|conn| self.listeners.get(&conn))
                    {
                        Some(events) => {
                            let _ = events.send(palette::event(source, command).to_string());
                        }
                        None => info!("{}", serde_json::to_string(&effect).unwrap_or_default()),
                    }
                }
                Effect::TrayActivated { .. } => {
                    info!("{}", serde_json::to_string(&effect).unwrap_or_default())
                }
            }
        }
    }
}
