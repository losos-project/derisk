//! The palette's conversation with the assistant.

use super::{Prompt, pick::Pick};
use crate::{
    palette::{self, Entry},
    shell::Shell,
};
use derisk_actions::{
    action::Action,
    conversation::{StepStatus, Turn},
};
use derisk_words::t;

/// A natural-language request typed in the palette.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ask {
    /// The request.
    pub text: String,
    /// The person confirmed a destructive session operation in it.
    pub confirmed: bool,
}

impl Prompt {
    /// The turns to show, oldest first, and whether each is newer than the
    /// palette's opening. They count as looked at from now on.
    pub fn turns<'a>(&mut self, shell: &'a Shell) -> Vec<(&'a Turn, bool)> {
        self.seen = shell.conversation.last_id().unwrap_or(0).max(self.seen);
        let turns = shell.conversation.turns();
        let shown = turns.filter(|turn| turn.id > self.cleared);
        shown.map(|t| (t, t.id > self.opened_turn)).collect()
    }

    /// The newest turn the person has looked at.
    #[must_use]
    pub fn seen(&self) -> u64 {
        self.seen
    }

    /// Whether a step of the model's request waits for the person to allow
    /// it.
    fn asking(shell: &Shell) -> bool {
        shell
            .model_running
            .and_then(|turn| shell.conversation.turn(turn))
            .is_some_and(|t| t.steps.iter().any(|s| s.status == StepStatus::Asking))
    }

    pub(super) fn allow(&mut self, allow: bool, shell: &Shell) {
        if Self::asking(shell) {
            self.for_model.answers.push(allow);
        }
    }

    /// Starts a new conversation. A cleared one has no turn left to answer.
    pub(super) fn clear(&mut self, shell: &Shell) {
        self.seen = shell.conversation.last_id().unwrap_or(0).max(self.seen);
        self.cleared = self.seen;
        self.for_model.stop = true;
    }

    /// Sends what is typed. With nothing typed it allows the step the model
    /// asks about.
    pub(super) fn send(&mut self, shell: &Shell) -> Vec<Action> {
        let text = self.query.trim().to_owned();
        if text.is_empty() {
            self.allow(true, shell);
            return Vec::new();
        }
        let preview = palette::ask(&text);
        let again = t!("This ends your session. Press Enter again to go ahead.");
        if preview.confirm && !self.confirmed(text.clone(), again.to_owned()) {
            return Vec::new();
        }
        self.ask(&preview, text, shell)
    }

    /// Queues a request for the assistant and clears the field.
    pub(super) fn ask(&mut self, preview: &Entry, text: String, shell: &Shell) -> Vec<Action> {
        self.asks.push(Ask {
            text,
            confirmed: preview.confirm,
        });
        // Its turn is the next one; once it is done the palette folds away.
        self.asked_after = Some(shell.conversation.last_id().unwrap_or(0));
        self.query.clear();
        self.revision += 1;
        self.picked = Pick::Best;
        self.armed = None;
        self.message = None;
        let leaves = Self::leaves_overview(&preview.actions, shell);
        leaves.into_iter().collect()
    }

    /// Whether the request sent from here went through, so that the palette
    /// can go. One that failed keeps it open to show why, a model's answer
    /// stays to be read, and so does typing something else.
    pub fn went_through(&mut self, shell: &Shell) -> bool {
        let turn = self
            .asked_after
            .and_then(|after| shell.conversation.turns().find(|t| t.id > after));
        let Some(turn) = turn.filter(|turn| turn.is_settled()) else {
            return false;
        };
        let done = turn.error.is_none()
            && turn.answer.is_none()
            && !turn.steps.is_empty()
            && turn.steps.iter().all(|s| s.status == StepStatus::Done);
        if !done || !self.query.is_empty() {
            self.asked_after = None;
        }
        self.asked_after.is_some()
    }

    /// Requests typed since the last call, for the host to run with
    /// [`Shell::ask`] as [`Source::User`](derisk_actions::conversation::Source::User).
    pub fn take_asks(&mut self) -> Vec<Ask> {
        std::mem::take(&mut self.asks)
    }

    /// Whether the person allowed each step the language model asked about
    /// since the last call, and whether they stopped it.
    pub fn take_model_answers(&mut self) -> (Vec<bool>, bool) {
        let said = std::mem::take(&mut self.for_model);
        (said.answers, said.stop)
    }
}
