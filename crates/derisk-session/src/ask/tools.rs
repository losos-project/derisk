//! Running the tools the model calls.

use std::{path::Path, sync::atomic::Ordering};

use derisk_actions::conversation::StepStatus;
use derisk_ipc::{
    ipc,
    model::{self, Desktop, Ran, Tool},
};
use derisk_settings_model::Settings;

use super::desktop::{SessionDesktop, locked};

impl Desktop for SessionDesktop {
    fn run(&mut self, tool: &Tool) -> Ran {
        let asking = tool.needs_approval();
        let (turn, label) = (self.turn, tool.label());
        let action = match tool {
            Tool::Act(action) => Some(action.clone()),
            _ => None,
        };
        let status = if asking {
            StepStatus::Asking
        } else {
            StepStatus::Waiting
        };
        // The turn is gone when the person cleared the conversation, which
        // ends the request too.
        let Some(Some(step)) = self.call(move |session| {
            session
                .shell
                .conversation
                .push_step(turn, label, action, status)
        }) else {
            return Ran::Stopped;
        };
        if asking {
            match self.approval() {
                None => {
                    self.set(step, StepStatus::Skipped);
                    return Ran::Stopped;
                }
                Some(false) => {
                    self.set(step, StepStatus::Failed("You didn't allow it".to_owned()));
                    return Ran::Refused;
                }
                Some(true) => self.set(step, StepStatus::Waiting),
            }
        }
        let settings = derisk_settings_model::default_path();
        let result = match tool {
            Tool::GetDesktop => self
                .call(|session| model::describe(&ipc::state(&session.shell), &session.shell.apps))
                .ok_or_else(locked),
            Tool::ListApps => self.call(|session| session.app_list()).ok_or_else(locked),
            // Its step is done when the window opens.
            Tool::OpenApp { app } => return ran(self.open(app.clone(), step)),
            // The shell marks the step itself: done, failed, or waiting for
            // a window.
            Tool::Act(action) => {
                let action = action.clone();
                return ran(self
                    .call(move |session| session.model_act(action, Some(step)))
                    .ok_or_else(locked)
                    .and_then(|r| r));
            }
            Tool::GetSettings => Ok(settings_text(settings.as_deref())),
            Tool::ChangeSetting { key, value } => change_setting(settings.as_deref(), key, value),
            Tool::FindElements { .. }
            | Tool::Click { .. }
            | Tool::TypeText { .. }
            | Tool::PressKeys { .. } => match tool.request() {
                Some(request) => self.agent(&request),
                None => Err("not a desktop request".to_owned()),
            },
        };
        self.set(
            step,
            match &result {
                Ok(_) => StepStatus::Done,
                Err(e) => StepStatus::Failed(e.clone()),
            },
        );
        ran(result)
    }

    fn working(&mut self, what: &str) {
        let (turn, what) = (self.turn, what.to_owned());
        self.call(move |session| session.shell.conversation.set_working(turn, &what));
    }

    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }
}

fn ran(result: Result<String, String>) -> Ran {
    match result {
        Ok(text) => Ran::Done(text),
        Err(e) => Ran::Failed(e),
    }
}

/// The settings as `get_settings` reads them: every line of the file but
/// the shortcuts, which are many and not the model's to rebind.
fn settings_text(path: Option<&Path>) -> String {
    let settings = path
        .and_then(|p| Settings::load(p).ok())
        .map(|(s, _)| s)
        .unwrap_or_default();
    settings
        .to_text()
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("shortcut."))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Changes one setting in the settings file, which the session and the
/// Settings app both follow.
fn change_setting(path: Option<&Path>, key: &str, value: &str) -> Result<String, String> {
    // Where requests go is the person's to choose, in Settings: a model
    // that pointed them at another server would hear every later one.
    if key.starts_with("assistant.") || key.starts_with("shortcut.") {
        return Err(format!("{key} is only changed in the Settings app"));
    }
    let path = path.ok_or("there is no settings file")?;
    let (mut settings, _) = Settings::load(path).map_err(|e| e.to_string())?;
    if !settings.set(key, value) {
        return Err(format!(
            "{key} can't be set to \"{value}\"; get_settings lists the keys and their values"
        ));
    }
    settings.save(path).map_err(|e| e.to_string())?;
    Ok(format!("{key} is now {value}."))
}
