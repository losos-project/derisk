//! The setup wizard while it is open: its steps, and how far the answers let
//! the user go.

use super::AppSetup;
use derisk_words::mark;

/// The wizard's steps, in order.
pub const STEPS: [&str; 5] = [
    mark!("App kind"),
    mark!("Language"),
    mark!("Package"),
    mark!("What it does"),
    mark!("Prompt"),
];

/// The wizard while it is open.
pub struct SetupForm {
    pub step: usize,
    pub setup: AppSetup,
    /// The prompt as shown in the last step; the user may have edited it.
    pub prompt: String,
    /// Whether `prompt` was edited since it was composed, so going back and
    /// changing an answer does not throw the edit away unasked.
    pub prompt_edited: bool,
    /// The project being set up again, or `None` for a new one.
    pub project_id: Option<String>,
}

pub enum SetupAction {
    Cancel,
    /// Create or update the project and send the prompt.
    Start,
}

impl SetupForm {
    #[must_use]
    pub fn new(setup: AppSetup, project_id: Option<String>) -> Self {
        let prompt = setup.prompt();
        Self {
            step: 0,
            setup,
            prompt,
            prompt_edited: false,
            project_id,
        }
    }

    /// Moves to `step`, composing the prompt afresh on the last step unless
    /// the user already edited it.
    pub fn go_to(&mut self, step: usize) {
        if step == STEPS.len() - 1 && !self.prompt_edited {
            self.prompt = self.setup.prompt();
        }
        self.step = step;
    }

    /// The furthest step the answers so far let the user reach.
    #[must_use]
    pub fn reachable(&self) -> usize {
        (0..STEPS.len() - 1)
            .find(|step| self.setup.problem(*step).is_some())
            .unwrap_or(STEPS.len() - 1)
    }
}
