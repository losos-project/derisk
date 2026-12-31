//! A reply the model is still working on.

use std::{sync::mpsc, time::Duration};

use crate::protocol::EnhancedAssistanceStep;

/// The steps of one reply, as they come. Dropping it ends the model's work
/// on them.
pub struct Thought {
    steps: mpsc::Receiver<Result<EnhancedAssistanceStep, String>>,
    call: Option<ureq::Agent>,
}

/// What a [`Thought`] came to by now.
#[derive(Clone, Debug, PartialEq)]
pub enum Next {
    /// One more step.
    Step(EnhancedAssistanceStep),
    /// Nothing yet.
    NotYet,
    /// The reply is over.
    End,
    /// There is no reply, for this reason.
    Failed(String),
}

impl Thought {
    /// The reply that `steps` brings, over `call`.
    #[must_use]
    pub fn new(
        steps: mpsc::Receiver<Result<EnhancedAssistanceStep, String>>,
        call: ureq::Agent,
    ) -> Self {
        Self {
            steps,
            call: Some(call),
        }
    }

    /// Waits up to `patience` for the next step.
    #[must_use]
    pub fn next(&self, patience: Duration) -> Next {
        match self.steps.recv_timeout(patience) {
            Ok(Ok(step)) => Next::Step(step),
            Ok(Err(why)) => Next::Failed(why),
            Err(mpsc::RecvTimeoutError::Timeout) => Next::NotYet,
            Err(mpsc::RecvTimeoutError::Disconnected) => Next::End,
        }
    }
}

impl From<Result<Vec<EnhancedAssistanceStep>, String>> for Thought {
    /// A reply that is complete.
    fn from(reply: Result<Vec<EnhancedAssistanceStep>, String>) -> Self {
        let (step, steps) = mpsc::channel();
        match reply {
            Ok(all) => all.into_iter().for_each(|one| drop(step.send(Ok(one)))),
            Err(why) => drop(step.send(Err(why))),
        }
        Self { steps, call: None }
    }
}

impl Drop for Thought {
    fn drop(&mut self) {
        // Closing the connection is what makes the server stop, too.
        if let Some(call) = self.call.take() {
            call.shutdown();
        }
    }
}
