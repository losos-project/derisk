//! Actions the host carries out: starting apps, opening pages, reporting problems.

use std::path::{Path, PathBuf};

use super::{
    Shell,
    error::Error,
    open::{agent_url, is_web_url, openable},
};
use derisk_actions::{action::Effect, menu, report, systemd};
use serde_json::Value;

impl Shell {
    /// Notes that `app` is opened now, by its `.desktop` file's ID, so that
    /// an app opened by another name of it is not suggested twice.
    fn remember(&mut self, app: &str) {
        let app = self.apps.id(app).unwrap_or(app);
        self.habits.record(app, self.clock.hour);
    }

    /// [`Action::Launch`](derisk_actions::action::Action::Launch).
    pub(super) fn launch(&mut self, app: String) -> Result<Vec<Effect>, Error> {
        if !systemd::is_launchable(&app) {
            return Err(Error::NotLaunchable(app));
        }
        self.remember(&app);
        Ok(vec![Effect::Launch { app }])
    }

    /// [`Action::LaunchAction`](derisk_actions::action::Action::LaunchAction).
    pub(super) fn launch_action(&mut self, app: String, id: String) -> Result<Vec<Effect>, Error> {
        if !systemd::is_launchable(&app) {
            return Err(Error::NotLaunchable(app));
        }
        if !derisk_desktop::desktop::is_action_id(&id) {
            return Err(Error::UnknownAction(id));
        }
        self.remember(&app);
        Ok(vec![Effect::LaunchAction { app, id }])
    }

    /// [`Action::OpenIn`](derisk_actions::action::Action::OpenIn).
    pub(super) fn open_in(&mut self, app: String, path: PathBuf) -> Result<Vec<Effect>, Error> {
        if !systemd::is_launchable(&app) {
            return Err(Error::NotLaunchable(app));
        }
        self.remember(&app);
        Ok(vec![Effect::OpenIn { app, path }])
    }

    /// [`Action::Open`](derisk_actions::action::Action::Open).
    pub(super) fn open(path: String) -> Result<Vec<Effect>, Error> {
        if !openable(Path::new(&path)) {
            return Err(Error::NotOpenable(path));
        }
        Ok(vec![Effect::Open { path }])
    }

    /// [`Action::SearchWeb`](derisk_actions::action::Action::SearchWeb).
    pub(super) fn search_web(&self, query: &str) -> Result<Vec<Effect>, Error> {
        let engine = self.effects.search.ok_or(Error::NoSearchEngine)?;
        // An https URL, so xdg-open cannot read it as an option.
        Ok(vec![Effect::Open {
            path: engine.url(query),
        }])
    }

    /// [`Action::OpenUrl`](derisk_actions::action::Action::OpenUrl).
    pub(super) fn open_url(url: String) -> Result<Vec<Effect>, Error> {
        if !is_web_url(&url) {
            return Err(Error::NotOpenable(url));
        }
        Ok(vec![Effect::Open { path: url }])
    }

    /// [`Action::ActivateMenu`](derisk_actions::action::Action::ActivateMenu).
    pub(super) fn activate_menu(
        &mut self,
        window: Option<u64>,
        item: String,
    ) -> Result<Vec<Effect>, Error> {
        let w = self.target(window)?;
        if let Some(action) = menu::shell_action(&item, w.get()) {
            return self.apply(action);
        }
        Ok(vec![Effect::MenuActivated {
            window: w.get(),
            item,
        }])
    }

    /// [`Action::AskAgent`](derisk_actions::action::Action::AskAgent). The
    /// Agent's desktop entry claims the `derisk-agent:` scheme, which hands
    /// the request to its open window or opens one; xdg-open cannot read a
    /// URL that starts with it as an option.
    pub(super) fn ask_agent(text: &str) -> Effect {
        Effect::Open {
            path: agent_url(text),
        }
    }

    /// [`Action::PaletteCommand`](derisk_actions::action::Action::PaletteCommand).
    pub(super) fn palette_command(
        &self,
        source: String,
        command: Value,
    ) -> Result<Vec<Effect>, Error> {
        if !self.palette_sources.has(&source) {
            return Err(Error::UnknownPaletteSource(source));
        }
        Ok(vec![Effect::PaletteCommand { source, command }])
    }

    /// [`Action::ActivateTray`](derisk_actions::action::Action::ActivateTray).
    pub(super) fn activate_tray(
        &self,
        id: String,
        item: Option<String>,
    ) -> Result<Vec<Effect>, Error> {
        if !self.tray.items().any(|i| i.id == id) {
            return Err(Error::UnknownTrayItem(id));
        }
        Ok(vec![Effect::TrayActivated { id, item }])
    }

    /// [`Action::ActivateWidget`](derisk_actions::action::Action::ActivateWidget).
    pub(super) fn activate_widget(&self, id: String, item: String) -> Result<Vec<Effect>, Error> {
        if !self.widgets.has_button(&id, &item) {
            return Err(Error::UnknownWidgetButton(id, item));
        }
        Ok(vec![Effect::WidgetActivated { id, item }])
    }

    /// [`Action::RestartUnit`](derisk_actions::action::Action::RestartUnit).
    pub(super) fn restart_unit(&self, unit: String) -> Result<Vec<Effect>, Error> {
        self.check_failed_unit(&unit)?;
        Ok(vec![Effect::RestartUnit { unit }])
    }

    /// [`Action::ResetFailed`](derisk_actions::action::Action::ResetFailed).
    pub(super) fn reset_failed(&mut self, unit: String) -> Result<Vec<Effect>, Error> {
        self.check_failed_unit(&unit)?;
        self.failed_units.retain(|u| *u != unit);
        Ok(vec![Effect::ResetFailed { unit }])
    }

    /// [`Action::ReportUnit`](derisk_actions::action::Action::ReportUnit).
    pub(super) fn report_unit(&self, unit: String) -> Result<Vec<Effect>, Error> {
        self.check_failed_unit(&unit)?;
        Ok(vec![Effect::Report {
            problem: report::Problem::Failed { unit, user: true },
            window: None,
        }])
    }

    fn check_failed_unit(&self, unit: &str) -> Result<(), Error> {
        if self.failed_units.iter().any(|u| u == unit) {
            Ok(())
        } else {
            Err(Error::UnknownUnit(unit.to_owned()))
        }
    }

    /// [`Action::ReportWindow`](derisk_actions::action::Action::ReportWindow). The
    /// host knows what the window's process is and how long it has been
    /// silent; it fills them in.
    pub(super) fn report_window(&self, window: Option<u64>) -> Result<Vec<Effect>, Error> {
        let window = self.target(window)?;
        let app = self.windows[&window].app_id.clone();
        Ok(vec![Effect::Report {
            problem: report::Problem::NotResponding {
                app,
                pid: None,
                seconds: 0,
            },
            window: Some(window.get()),
        }])
    }
}
