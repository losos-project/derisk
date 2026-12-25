//! The agent conversation shown in the command palette.
//!
//! Every natural-language request, from the person at the palette or from
//! an external agent over the agent protocol, becomes a [`Turn`]: the
//! request, the steps the assistant planned, and how each step went. Steps
//! that wait for a launched app's window stay [`StepStatus::Waiting`] until
//! it maps, so the palette shows progress as it happens.
//!
//! A request the built-in assistant does not follow can go to a language
//! model instead (`derisk_ipc::model`). Its turn starts with no steps and
//! gains one per tool the model calls, says what the model is doing while
//! it works, and ends with the model's answer.

use std::collections::VecDeque;

use crate::action::Action;

mod turn;
pub use turn::{Source, Step, StepStatus, Turn};

/// Turns kept; older ones are dropped.
pub const MAX_TURNS: usize = 50;

/// A reference to one step of one turn.
pub type StepRef = (u64, usize);

/// Recent turns, oldest first.
#[derive(Clone, Debug, Default)]
pub struct Conversation {
    turns: VecDeque<Turn>,
    next_id: u64,
}

impl Conversation {
    /// Recent turns, oldest first.
    #[must_use]
    pub fn turns(&self) -> impl DoubleEndedIterator<Item = &Turn> {
        self.turns.iter()
    }

    /// The newest turn's ID, if any.
    #[must_use]
    pub fn last_id(&self) -> Option<u64> {
        self.turns.back().map(|t| t.id)
    }

    /// Starts a turn for `request` with planned `actions`, all waiting.
    pub fn start(&mut self, source: Source, request: &str, actions: &[Action]) -> u64 {
        self.next_id += 1;
        if self.turns.len() == MAX_TURNS {
            self.turns.pop_front();
        }
        self.turns.push_back(Turn {
            id: self.next_id,
            source,
            request: request.trim().to_owned(),
            steps: actions
                .iter()
                .map(|a| Step {
                    action: Some(a.clone()),
                    label: a.label(),
                    status: StepStatus::Waiting,
                })
                .collect(),
            error: None,
            working: None,
            answer: None,
        });
        self.next_id
    }

    /// Starts a turn the model answers, with no steps yet and `working`
    /// saying what it does first.
    pub fn start_model(&mut self, request: &str, working: &str) -> u64 {
        let id = self.start(Source::User, request, &[]);
        if let Some(turn) = self.turn_mut(id) {
            turn.working = Some(working.to_owned());
        }
        id
    }

    /// Adds a step to `turn`; `None` once the turn was dropped.
    pub fn push_step(
        &mut self,
        turn: u64,
        label: String,
        action: Option<Action>,
        status: StepStatus,
    ) -> Option<StepRef> {
        let t = self.turn_mut(turn)?;
        t.steps.push(Step {
            action,
            label,
            status,
        });
        Some((turn, t.steps.len() - 1))
    }

    /// Says what the model answering `turn` is doing now.
    pub fn set_working(&mut self, turn: u64, working: &str) {
        if let Some(t) = self.turn_mut(turn) {
            t.working = Some(working.to_owned());
        }
    }

    /// Ends `turn` with the model's answer, or why it failed.
    pub fn finish(&mut self, turn: u64, outcome: Result<String, String>) {
        if let Some(t) = self.turn_mut(turn) {
            t.working = None;
            match outcome {
                Ok(answer) => t.answer = Some(answer),
                Err(error) => t.error = Some(error),
            }
        }
    }

    /// One turn, by ID.
    #[must_use]
    pub fn turn(&self, id: u64) -> Option<&Turn> {
        self.turns.iter().find(|t| t.id == id)
    }

    fn turn_mut(&mut self, id: u64) -> Option<&mut Turn> {
        self.turns.iter_mut().find(|t| t.id == id)
    }

    /// Records a request that was not understood.
    pub fn not_understood(&mut self, source: Source, request: &str, error: &str) -> u64 {
        let id = self.start(source, request, &[]);
        if let Some(turn) = self.turns.back_mut() {
            turn.error = Some(error.to_owned());
        }
        id
    }

    /// Sets a step's status; unknown (dropped) turns are ignored.
    pub fn set(&mut self, (turn, step): StepRef, status: StepStatus) {
        if let Some(s) = self.turn_mut(turn).and_then(|t| t.steps.get_mut(step)) {
            s.status = status;
        }
    }

    /// Forgets every turn.
    pub fn clear(&mut self) {
        self.turns.clear();
    }
}
