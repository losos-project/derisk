//! The language model's requests.

use derisk_actions::{
    action::Action,
    conversation::{Source, StepRef},
};
use derisk_ipc::model;
use derisk_words::t;

use super::session::Session;

impl Session {
    /// Starts the model on `text`, in a turn of its own.
    pub(super) fn ask_model(&mut self, text: &str, config: model::Config) {
        let Some(asking) = &mut self.asking else {
            self.shell.conversation.not_understood(
                Source::User,
                text,
                t!("The language model's thread did not start"),
            );
            return;
        };
        let turn = self.shell.conversation.start_model(text, t!("Thinking…"));
        self.shell.model_running = Some(turn);
        if let Err(e) = asking.ask(turn, text, config) {
            self.shell.conversation.finish(turn, Err(e.to_owned()));
            self.shell.model_running = asking.running();
        }
    }

    /// The model's thread finished turn `turn`.
    pub(crate) fn model_finished(
        &mut self,
        turn: u64,
        outcome: std::result::Result<String, String>,
    ) {
        self.shell.conversation.finish(turn, outcome);
        if let Some(asking) = &mut self.asking {
            asking.finished(turn);
            self.shell.model_running = asking.running();
        }
    }

    /// Whether the lock screen is up, when agents get nothing.
    pub(crate) fn is_locked(&self) -> bool {
        self.lock.is_locked()
    }

    /// Runs one of the model's actions as an agent's, as step `step` of
    /// its turn when it has one.
    pub(crate) fn model_act(
        &mut self,
        action: Action,
        step: Option<StepRef>,
    ) -> std::result::Result<String, String> {
        let did = model::did(&action);
        let outcome = self.shell.as_agent(|shell| match step {
            Some(step) => shell.run_step(action, step),
            None => shell.run([action]),
        });
        self.perform(outcome.effects);
        outcome.result.map(|()| did).map_err(|e| e.to_string())
    }
}
