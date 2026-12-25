//! Actions the host carries out: starting apps, opening pages, reporting problems.

use std::path::{Path, PathBuf};

use super::{
    Shell,
    error::Error,
    open::{is_web_url, openable},
};
use derisk_actions::{action::Effect, menu, report, systemd};

impl Shell {
    /// [`Action::Launch`](derisk_actions::action::Action::Launch).
    pub(super) fn launch(&mut self, app: String) -> Result<Vec<Effect>, Error> {
        if !systemd::is_launchable(&app) {
            return Err(Error::NotLaunchable(app));
        }
        self.habits.record(&app, self.clock.hour);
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
        self.habits.record(&app, self.clock.hour);
        Ok(vec![Effect::LaunchAction { app, id }])
    }

    /// [`Action::OpenIn`](derisk_actions::action::Action::OpenIn).
    pub(super) fn open_in(&mut self, app: String, path: PathBuf) -> Result<Vec<Effect>, Error> {
        if !systemd::is_launchable(&app) {
            return Err(Error::NotLaunchable(app));
        }
        self.habits.record(&app, self.clock.hour);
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

    pub(super) fn check_failed_unit(&self, unit: &str) -> Result<(), Error> {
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
