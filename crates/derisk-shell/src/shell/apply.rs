//! Applying one action.

use mcsapi::Layout;

use super::{Shell, error::Error, open::agent_url, window::Mode};
use derisk_actions::{
    action::{Action, Effect, LayoutKind},
    report,
};

impl Shell {
    /// Applies one action, returning work for the host.
    ///
    /// Workspaces the action leaves empty are closed, unless active.
    pub fn apply(&mut self, action: Action) -> Result<Vec<Effect>, Error> {
        let result = self.apply_action(action);
        self.prune_workspaces();
        result
    }

    fn apply_action(&mut self, action: Action) -> Result<Vec<Effect>, Error> {
        if !matches!(action, Action::Snap { .. }) {
            self.snap_assist = None;
        }
        match action {
            Action::Launch { app } => return self.launch(app),
            Action::LaunchAction { app, id } => return self.launch_action(app, id),
            Action::OpenIn { app, path } => return self.open_in(app, path),
            Action::Close { window } => {
                let window = self.target(window)?.get();
                return Ok(vec![Effect::Close { window }]);
            }
            Action::Focus { window } => {
                let w = self.target(Some(window))?;
                self.focus(w)?;
            }
            Action::FocusNext => self.focus_visible(true, true),
            Action::FocusPrevious => self.focus_visible(false, true),
            Action::Promote => {
                let w = self.target(None)?;
                self.set_mode(w, Mode::Tiled)?;
                self.desktop.promote_focused();
            }
            Action::Snap { window, zone } => {
                let w = self.target(window)?;
                self.snap(w, zone)?;
            }
            Action::Nudge { window, direction } => return self.nudge(window, direction),
            Action::Tile { window } => {
                let w = self.target(window)?;
                self.set_mode(w, Mode::Tiled)?;
            }
            Action::Float { window } => {
                let w = self.target(window)?;
                self.float(w)?;
            }
            Action::ToggleMaximize { window } => return self.toggle_maximize(window),
            Action::KeepOnTop { window, on } => return self.keep_on_top(window, on),
            Action::Minimize { window } => return self.minimize(window),
            Action::Restore { window } => {
                let w = self.target(Some(window))?;
                self.focus(w)?;
            }
            Action::SwitchWorkspace { workspace: n } => {
                let ws = self.workspace(n)?;
                self.desktop.switch_to(ws)?;
            }
            Action::MoveToWorkspace {
                window,
                workspace: n,
            } => {
                let w = self.target(window)?;
                let ws = self.workspace(n)?;
                self.desktop.move_window(w, ws)?;
            }
            Action::SetLayout { layout } => self.desktop.set_layout(match layout {
                LayoutKind::Spiral => Layout::Spiral,
                LayoutKind::Tall => Layout::Tall,
                LayoutKind::Monocle => Layout::Monocle,
            }),
            Action::Overview { visible } => {
                self.overview = visible.unwrap_or(!self.overview);
                self.drag = None;
            }
            Action::Palette { visible } => {
                self.palette = visible.unwrap_or(!self.palette);
                self.drag = None;
            }
            Action::Keyboard { visible } => {
                self.keyboard = visible.unwrap_or(!self.keyboard);
            }
            Action::ShortcutHelp { visible } => {
                self.shortcut_help = visible.unwrap_or(!self.shortcut_help);
            }
            Action::Tutorial { visible } => return self.show_tutorial(visible),
            Action::ShowDesktop => self.show_desktop(),
            Action::StepWorkspace { by, carry_window } => {
                return self.step_workspace(by, carry_window);
            }
            Action::Screenshot => return Ok(vec![Effect::Screenshot]),
            Action::ConfirmSession { op } => return self.ask_to_confirm(op),
            Action::Open { path } => return Self::open(path),
            Action::SearchWeb { query } => return self.search_web(&query),
            Action::OpenUrl { url } => return Self::open_url(url),
            Action::PaletteCommand { source, command } => {
                if !self.palette_sources.has(&source) {
                    return Err(Error::UnknownPaletteSource(source));
                }
                return Ok(vec![Effect::PaletteCommand { source, command }]);
            }
            Action::AskAgent { text } => {
                // The Agent's desktop entry claims the derisk-agent: scheme,
                // which hands the request to its open window or opens one;
                // xdg-open cannot read a URL that starts with it as an option.
                return Ok(vec![Effect::Open {
                    path: agent_url(&text),
                }]);
            }
            Action::ActivateMenu { window, item } => return self.activate_menu(window, item),
            Action::Session { op, confirmed } => return self.session(op, confirmed),
            Action::Confirm { accept } => return self.confirm(accept),
            Action::ActivateTray { id, item } => {
                if !self.tray.items().any(|i| i.id == id) {
                    return Err(Error::UnknownTrayItem(id));
                }
                return Ok(vec![Effect::TrayActivated { id, item }]);
            }
            Action::ActivateWidget { id, item } => {
                if !self.widgets.has_button(&id, &item) {
                    return Err(Error::UnknownWidgetButton(id, item));
                }
                return Ok(vec![Effect::WidgetActivated { id, item }]);
            }
            Action::RestartUnit { unit } => {
                self.check_failed_unit(&unit)?;
                return Ok(vec![Effect::RestartUnit { unit }]);
            }
            Action::ResetFailed { unit } => {
                self.check_failed_unit(&unit)?;
                self.failed_units.retain(|u| *u != unit);
                return Ok(vec![Effect::ResetFailed { unit }]);
            }
            Action::ReportUnit { unit } => {
                self.check_failed_unit(&unit)?;
                return Ok(vec![Effect::Report {
                    problem: report::Problem::Failed { unit, user: true },
                    window: None,
                }]);
            }
            Action::ReportWindow { window } => return self.report_window(window),
            Action::ReportStuck {
                app,
                label,
                seconds,
                pid,
            } => {
                return Ok(vec![Effect::Report {
                    problem: report::Problem::Stuck {
                        app,
                        action: label,
                        seconds,
                        pid,
                    },
                    window: None,
                }]);
            }
        }
        Ok(Vec::new())
    }
}
