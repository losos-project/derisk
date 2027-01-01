//! `derisk-agent enhanced-assistance`: the process derisk runs beside its overlay. It
//! lives from the overlay's opening until Stop, which kills it.

use derisk_words::t;
use std::path::PathBuf;

use serde_json::Value;

use crate::{
    EnhancedAssistanceRunner, LoopConfig, LoopOutcome, NearestVlm, UnixDesktopClient,
    desktop::{DesktopClient as _, DesktopError},
    events::EnhancedAssistanceEvent,
};

/// Enhanced Assistance's agent for one opening of the overlay.
pub struct Service;

impl Service {
    /// Serves the session whose agent protocol is on `socket`, or on the
    /// usual one, until Enhanced Assistance stops.
    ///
    /// # Errors
    /// When there is no session on the socket, or it goes away.
    pub fn run(socket: Option<PathBuf>) -> Result<(), String> {
        let socket = socket.map_or_else(UnixDesktopClient::default_socket, Ok)?;
        let desktop = UnixDesktopClient::connect(&socket)?;
        let now = desktop.subscribe()?;
        Self::serve(&desktop, &now)?;
        Ok(())
    }

    /// Goes from one goal to the next, beginning as things are `now`.
    fn serve(desktop: &UnixDesktopClient, now: &Value) -> Result<(), DesktopError> {
        let mut runner = EnhancedAssistanceRunner::new(
            desktop,
            NearestVlm::default(),
            LoopConfig::from_json(now),
        );
        let mut next = match EnhancedAssistanceEvent::from_json(&now["asked"]) {
            Some(EnhancedAssistanceEvent::UserPrompt { text, .. }) => Some(text),
            _ => runner.next_goal(),
        };
        while let Some(goal) = next {
            let said = match runner.run(goal) {
                Ok(LoopOutcome::Completed { summary, .. }) => summary,
                Ok(LoopOutcome::MaxSteps { steps }) => {
                    t!("Gave up after %{steps} looks at the screen", steps)
                }
                Ok(LoopOutcome::Stopped { .. }) => break,
                Err(error) => error,
            };
            desktop.status(&said, None)?;
            next = runner.next_goal();
        }
        Ok(())
    }
}
