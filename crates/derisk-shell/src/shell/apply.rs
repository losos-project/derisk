//! Applying one action.

use mcsapi::Layout;

use super::{Shell, error::Error, overlays::Overlay, window::Mode};
use derisk_actions::{
    action::{Action, Effect, LayoutKind},
    report::Problem,
};

impl Shell {
    /// Applies one action, returning work for the host. Workspaces it leaves
    /// empty are closed, unless active.
    ///
    /// # Errors
    /// The action names something that is not there, or may not be done now.
    pub fn apply(&mut self, action: Action) -> Result<Vec<Effect>, Error> {
        let result = self.apply_action(action);
        self.prune_workspaces();
        result
    }

    /// Arms that leave work for the host return it; the rest change only the
    /// shell.
    fn apply_action(&mut self, action: Action) -> Result<Vec<Effect>, Error> {
        if !matches!(action, Action::Snap { .. }) {
            self.snap_assist = None;
        }
        match action {
            Action::Launch { app } => return self.launch(app),
            Action::LaunchAction { app, id } => return self.launch_action(app, id),
            Action::OpenIn { app, path } => return self.open_in(app, path),
            Action::Open { path } => return Self::open(path),
            Action::OpenUrl { url } => return Self::open_url(url),
            Action::SearchWeb { query } => return self.search_web(&query),
            Action::AskAgent { text } => return Ok(vec![Self::ask_agent(&text)]),
            Action::Screenshot => return Ok(vec![Effect::Screenshot]),

            Action::Close { window } => {
                let window = self.target(window)?.get();
                return Ok(vec![Effect::Close { window }]);
            }
            Action::Focus { window } | Action::Restore { window } => {
                let window = self.target(Some(window))?;
                self.focus(window)?;
            }
            Action::FocusNext => self.focus_visible(true),
            Action::FocusPrevious => self.focus_visible(false),
            Action::Minimize { window } => return self.minimize(window),
            Action::KeepOnTop { window, on } => return self.keep_on_top(window, on),
            Action::ActivateMenu { window, item } => return self.activate_menu(window, item),

            Action::Promote => {
                self.set_mode(self.target(None)?, Mode::Tiled)?;
                self.desktop.promote_focused();
            }
            Action::Tile { window } => self.set_mode(self.target(window)?, Mode::Tiled)?,
            Action::Float { window } => self.float(self.target(window)?)?,
            Action::Snap { window, zone } => self.snap(self.target(window)?, zone)?,
            Action::Nudge { window, direction } => return self.nudge(window, direction),
            Action::ToggleMaximize { window } => return self.toggle_maximize(window),
            Action::Fullscreen { window, on } => return self.fullscreen(window, on),
            Action::SetLayout { layout } => self.desktop.set_layout(match layout {
                LayoutKind::Spiral => Layout::Spiral,
                LayoutKind::Tall => Layout::Tall,
                LayoutKind::Monocle => Layout::Monocle,
            }),

            Action::SwitchWorkspace { workspace } => {
                let workspace = self.workspace(workspace)?;
                self.show_workspace(workspace)?;
            }
            Action::MoveToWorkspace { window, workspace } => {
                let window = self.target(window)?;
                let workspace = self.workspace(workspace)?;
                self.carry(window, workspace)?;
            }
            Action::StepWorkspace { by, carry_window } => {
                return self.step_workspace(by, carry_window);
            }
            Action::ShowDesktop => self.show_desktop(),

            Action::Back => return self.back(),
            Action::Overview { visible } => self.show(Overlay::Overview, visible),
            Action::Palette { visible } => self.show(Overlay::Palette, visible),
            Action::Keyboard { visible } => self.show(Overlay::Keyboard, visible),
            Action::ShortcutHelp { visible } => self.show(Overlay::ShortcutHelp, visible),
            Action::Tutorial { visible } => return Ok(self.show_tutorial(visible)),

            Action::Session { op, confirmed } => return self.session(op, confirmed),
            Action::ConfirmSession { op } => return Ok(self.ask_to_confirm(op)),
            Action::Confirm { accept } => return self.confirm(accept),

            Action::PaletteCommand { source, command } => {
                return self.palette_command(source, command);
            }
            Action::ActivateTray { id, item } => return self.activate_tray(id, item),
            Action::ActivateWidget { id, item } => return self.activate_widget(id, item),

            Action::RestartUnit { unit } => return self.restart_unit(unit),
            Action::ResetFailed { unit } => return self.reset_failed(unit),
            Action::ReportUnit { unit } => return self.report_unit(unit),
            Action::ReportWindow { window } => return self.report_window(window),
            Action::ReportStuck {
                app,
                label,
                seconds,
                pid,
            } => {
                let problem = Problem::Stuck {
                    app,
                    action: label,
                    seconds,
                    pid,
                };
                let window = None;
                return Ok(vec![Effect::Report { problem, window }]);
            }
        }
        Ok(Vec::new())
    }
}
