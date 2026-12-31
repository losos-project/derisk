//! What comes before a step on the person's behalf: that it still fits the
//! screen, that they let it, and the pointer's way there.

use derisk_enhanced_assistance::EnhancedAssistanceMode;
use serde_json::json;

use crate::{
    desktop::{DesktopClient, DesktopError},
    glance::Glance,
    pace::Pace,
    protocol::EnhancedAssistanceStep,
    risk::Risk,
    runner::{EnhancedAssistanceRunner, Halt, Reply},
    vlm::VlmClient,
};

impl<D: DesktopClient, V: VlmClient> EnhancedAssistanceRunner<'_, D, V> {
    /// Gets as far as `step` itself, however often the person takes over on
    /// the way. Whether they let it be taken.
    pub(super) fn approach(
        &mut self,
        step: &EnhancedAssistanceStep,
        said: &str,
        reply: &Reply,
    ) -> Result<bool, Halt> {
        let mut allowed = false;
        let mut check = reply.fresh;
        loop {
            self.wait_for_the_person()?;
            if self.config.mode != EnhancedAssistanceMode::Act {
                return Err(Halt::LookAgain);
            }
            let now = self.desktop.tree(false)?;
            let now = Glance(&now);
            if (check || self.touched) && !now.agrees(Glance(&reply.seen), step) {
                self.history
                    .push(format!("{said}: not done, the screen had changed"));
                return Err(Halt::LookAgain);
            }
            if !allowed && let Some(what) = Risk::question(step, now, &self.typed) {
                if !self.may(&what)? {
                    return Ok(false);
                }
                // The screen may have changed while they thought about it.
                (allowed, check) = (true, reply.fresh);
                self.desktop.status(said, None)?;
                continue;
            }
            if self.go_to(step)? {
                return Ok(true);
            }
        }
    }

    /// Moves the pointer to where `step` is, unless the person takes it.
    fn go_to(&mut self, step: &EnhancedAssistanceStep) -> Result<bool, Halt> {
        let (EnhancedAssistanceStep::Click { x, y, .. }
        | EnhancedAssistanceStep::Scroll { x, y, .. }) = step
        else {
            return Ok(true);
        };
        let to = (*x, *y);
        for (x, y) in self.pace().way(self.pointer.unwrap_or(to), to) {
            if self.pointer == Some(to) {
                break;
            }
            self.rest(Pace::FRAME)?;
            if self.paused {
                return Ok(false);
            }
            let motion = json!({"type": "move", "x": x, "y": y});
            match self.desktop.input(vec![motion]) {
                Err(DesktopError::Refused(_)) => return Ok(true),
                moved => moved?,
            }
            self.pointer = Some((x, y));
        }
        Ok(true)
    }
}
