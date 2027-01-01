//! One step on the way to Tor, and where it stands.

use super::Part;

/// Where a step stands.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum State {
    /// It is done.
    Done,
    /// It is under way.
    Running,
    /// It is under way, and something holds it up.
    HeldUp,
    /// It stopped, and does not start again by itself.
    Failed,
    /// Its turn has not come.
    Waiting,
}

/// One step.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Step {
    /// What it does.
    label: &'static str,
    /// Where it stands.
    state: State,
    /// What there is to say about it, such as what holds it up.
    detail: Option<String>,
}

impl Step {
    /// The step called `label`, at `state`, and what there is to say of it.
    pub(super) const fn new(label: &'static str, state: State, detail: Option<String>) -> Self {
        Self {
            label,
            state,
            detail,
        }
    }

    /// What it does.
    #[must_use]
    pub const fn label(&self) -> &'static str {
        self.label
    }

    /// Where it stands.
    #[must_use]
    pub const fn state(&self) -> State {
        self.state
    }

    /// What there is to say about it, such as what holds it up.
    #[must_use]
    pub fn detail(&self) -> Option<&str> {
        self.detail.as_deref()
    }

    /// Says `detail` of it, or nothing.
    pub(super) fn say(&mut self, detail: Option<String>) {
        self.detail = detail;
    }

    /// Something holds it up: `why`.
    pub(super) fn hold_up(&mut self, why: String) {
        *self = Self::new(self.label, State::HeldUp, Some(why));
    }

    /// Has it wait again, with nothing to say.
    pub(super) fn wait(&mut self) {
        *self = Self::new(self.label, State::Waiting, None);
    }

    /// The step called `label`, as its `part` of the system is.
    pub(super) fn of(label: &'static str, part: Part, detail: Option<String>) -> Self {
        let state = match part {
            Part::On => State::Done,
            Part::Starting => State::Running,
            Part::Off => State::Failed,
        };
        Self::new(label, state, detail)
    }

    /// The step called `label`, under way until it is `done`.
    pub(super) fn until(label: &'static str, done: bool) -> Self {
        let part = if done { Part::On } else { Part::Starting };
        Self::of(label, part, None)
    }

    /// A list in its order: what follows a step that is not done waits for
    /// it, unless it is done already.
    pub(super) fn in_order(steps: Vec<Self>) -> Vec<Self> {
        let mut held = false;
        steps
            .into_iter()
            .map(|mut step| {
                let waits = held && !matches!(step.state, State::Done | State::Failed);
                held |= step.state != State::Done;
                if waits {
                    step.wait();
                }
                step
            })
            .collect()
    }
}
