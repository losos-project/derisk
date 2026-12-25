//! A desktop without a screen for the model to act on.

use derisk_actions::conversation::StepStatus;
use derisk_geom::geom::rect;
use derisk_ipc::{
    ipc,
    model::{self, Desktop, Ran, Tool},
};
use derisk_shell::shell::Shell;

/// The desktop as the session gives it to the model, on a headless shell:
/// its steps go into a turn of the conversation, and the person's answer
/// to every question is `allow`.
pub(super) struct Headless {
    pub(super) shell: Shell,
    pub(super) turn: u64,
    pub(super) allow: bool,
    pub(super) ran: Vec<Tool>,
    pub(super) working: Vec<String>,
}

impl Headless {
    pub(super) fn new(request: &str) -> Self {
        let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
        shell.map_window("firefox", "News - Firefox");
        shell.map_window("org.derisk.files", "Home");
        let turn = shell.conversation.start_model(request, "Thinking…");
        Self {
            shell,
            turn,
            allow: true,
            ran: Vec::new(),
            working: Vec::new(),
        }
    }
}

impl Desktop for Headless {
    fn run(&mut self, tool: &Tool) -> Ran {
        let action = match tool {
            Tool::Act(a) => Some(a.clone()),
            _ => None,
        };
        let status = if tool.needs_approval() {
            StepStatus::Asking
        } else {
            StepStatus::Waiting
        };
        let step = self
            .shell
            .conversation
            .push_step(self.turn, tool.label(), action, status)
            .unwrap();
        if tool.needs_approval() && !self.allow {
            self.shell
                .conversation
                .set(step, StepStatus::Failed("You didn't allow it".into()));
            return Ran::Refused;
        }
        self.ran.push(tool.clone());
        let result = match tool {
            Tool::GetDesktop => Ok(model::describe(&ipc::state(&self.shell), &self.shell.apps)),
            Tool::Act(action) => {
                let outcome = self
                    .shell
                    .as_agent(|shell| shell.run_step(action.clone(), step));
                return match outcome.result {
                    Ok(()) => Ran::Done(model::did(action)),
                    Err(e) => Ran::Failed(e.to_string()),
                };
            }
            Tool::OpenApp { app } => {
                let (w, _) = self.shell.map_window(app, app);
                Ok(format!("Opened {app} as window {}.", w.get()))
            }
            _ => Ok("Done.".into()),
        };
        self.shell.conversation.set(step, StepStatus::Done);
        match result {
            Ok(text) => Ran::Done(text),
            Err(e) => Ran::Failed(e),
        }
    }

    fn working(&mut self, what: &str) {
        self.working.push(what.to_owned());
        self.shell.conversation.set_working(self.turn, what);
    }

    fn stopped(&self) -> bool {
        false
    }
}

pub(super) fn window_of(shell: &Shell, app: &str) -> u64 {
    ipc::state(shell)
        .windows
        .iter()
        .find(|w| w.app_id == app)
        .map(|w| w.id)
        .unwrap()
}
