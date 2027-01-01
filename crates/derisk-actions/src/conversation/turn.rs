//! One request in the conversation: who made it, its steps, and how they
//! went.

use crate::action::Action;
use derisk_words::t;

/// Who made a request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Source {
    /// The person, typing in the palette.
    User,
    /// An external agent over the agent protocol.
    Agent,
}

/// How one step went.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StepStatus {
    /// Applied.
    Done,
    /// Waits for a launched app's window.
    Waiting,
    /// Failed with this message.
    Failed(String),
    /// Not attempted because an earlier step failed.
    Skipped,
    /// Waits for the person to allow it: the model wants to click, type or
    /// change a setting.
    Asking,
}

/// One planned action and its outcome.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Step {
    /// The action, when the step is one; a model's step that reads the
    /// desktop or clicks in an app has none.
    pub action: Option<Action>,
    /// A human description, from [`Action::label`].
    pub label: String,
    /// Outcome so far.
    pub status: StepStatus,
}

/// One request and what came of it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Turn {
    /// Increasing ID, for "seen" tracking.
    pub id: u64,
    /// Who asked.
    pub source: Source,
    /// What was asked.
    pub request: String,
    /// The steps, in order.
    pub steps: Vec<Step>,
    /// Set when the request was not understood, or the model failed.
    pub error: Option<String>,
    /// What the model is doing now ("Thinking…"); the turn is not settled
    /// while it is set.
    pub working: Option<String>,
    /// The model's answer, once it has one.
    pub answer: Option<String>,
}

impl Turn {
    /// A one-line summary of the outcome.
    #[must_use]
    pub fn reply(&self) -> String {
        if let Some(error) = &self.error {
            return error.clone();
        }
        if self.steps.iter().any(|s| s.status == StepStatus::Asking) {
            return t!("Waiting for you to allow the step above…").to_owned();
        }
        if let Some(working) = &self.working {
            return working.clone();
        }
        if let Some(answer) = &self.answer {
            return answer.clone();
        }
        let failed = self.steps.iter().find_map(|s| match &s.status {
            StepStatus::Failed(e) => Some((s.label.as_str(), e.as_str())),
            _ => None,
        });
        if let Some((label, error)) = failed {
            return t!("Stopped at \"%{label}\": %{error}", label, error);
        }
        let waiting = self
            .steps
            .iter()
            .filter(|s| s.status == StepStatus::Waiting)
            .count();
        match waiting {
            0 => t!("Done.").to_owned(),
            1 => t!("Waiting for the app's window to finish 1 step…").to_owned(),
            n => t!("Waiting for the app's window to finish %{n} steps…", n),
        }
    }

    /// Whether every step finished (done or failed) and the model, if one
    /// answers this turn, has, so nothing is pending.
    #[must_use]
    pub fn is_settled(&self) -> bool {
        self.working.is_none()
            && self
                .steps
                .iter()
                .all(|s| !matches!(s.status, StepStatus::Waiting | StepStatus::Asking))
    }
}
