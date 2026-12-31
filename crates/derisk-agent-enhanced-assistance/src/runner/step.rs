//! One step of the model's reply, on the desktop.

use derisk_enhanced_assistance::EnhancedAssistanceMode;
use serde_json::json;

use crate::{
    desktop::DesktopClient,
    keys::Pressed,
    protocol::EnhancedAssistanceStep,
    risk::Risk,
    runner::{EnhancedAssistanceRunner, Halt, Reply},
    vlm::VlmClient,
};

impl<D: DesktopClient, V: VlmClient> EnhancedAssistanceRunner<'_, D, V> {
    /// Carries `step` out, and says what it was.
    pub(super) fn take(
        &mut self,
        step: EnhancedAssistanceStep,
        reply: &mut Reply,
    ) -> Result<String, Halt> {
        let said = step.said();
        self.desktop.status(&said, None)?;
        let done = if !step.is_synthetic_input() {
            self.show(step)
        } else if self.config.mode == EnhancedAssistanceMode::Guide {
            self.guide(&step, reply)
        } else if self.approach(&step, &said, reply)? {
            self.perform(&step)
        } else {
            self.history.push(format!(
                "{said}: the person did not allow it. Do not try it again."
            ));
            return Err(Halt::LookAgain);
        };
        match done {
            Ok(how) => self.history.push(format!("{said}{how}")),
            // The model hears of it and works around it.
            Err(Halt::Refused(why)) => {
                self.history.push(format!("{said}: refused, {why}"));
                return Err(Halt::LookAgain);
            }
            Err(halt) => return Err(halt),
        }
        Ok(said)
    }

    /// Draws `step` for the person to take, and says so.
    fn guide(
        &self,
        step: &EnhancedAssistanceStep,
        reply: &mut Reply,
    ) -> Result<&'static str, Halt> {
        let drawing = step.to_guide_annotation(reply.shown.len());
        let Some(drawing) = drawing.filter(|_| self.config.guide_converts_input) else {
            return Ok(": blocked, in guide mode");
        };
        reply.shown.push(drawing);
        self.desktop.overlay_set(reply.shown.clone())?;
        Ok(": shown to the person, in guide mode")
    }

    fn show(&self, step: EnhancedAssistanceStep) -> Result<&'static str, Halt> {
        match step {
            EnhancedAssistanceStep::OverlaySet { primitives, .. } => {
                self.desktop.overlay_set(primitives)?;
            }
            EnhancedAssistanceStep::OverlayClear => self.desktop.overlay_clear()?,
            EnhancedAssistanceStep::Done {
                card: Some(card), ..
            } => self.desktop.overlay_set(vec![card])?,
            _ => {}
        }
        Ok("")
    }

    fn perform(&mut self, step: &EnhancedAssistanceStep) -> Result<&'static str, Halt> {
        match step {
            EnhancedAssistanceStep::Type { text, .. } => return self.write(text),
            EnhancedAssistanceStep::Act {
                element,
                action,
                value,
                ..
            } => self.desktop.act(*element, action, value.as_deref())?,
            _ => {}
        }
        if let Some(events) = step.to_ipc_input_events() {
            self.desktop.input(events)?;
        }
        if let EnhancedAssistanceStep::Key {
            name, modifiers, ..
        } = step
        {
            Pressed::of(&EnhancedAssistanceStep::chord(modifiers, name)).edit(&mut self.typed);
        }
        Ok("")
    }

    /// Types `text` a little at a time, until the person takes over.
    fn write(&mut self, text: &str) -> Result<&'static str, Halt> {
        let pace = self.pace();
        let mut done = String::new();
        for piece in pace.pieces(text) {
            let mut heard = self.rest(pace.keys());
            if heard.is_ok() && !self.paused {
                let letters = json!({"type": "text", "text": piece});
                heard = self.desktop.input(vec![letters]).map_err(Halt::from);
                if heard.is_ok() {
                    done += &piece;
                    continue;
                }
            }
            self.remember(&done);
            self.history.push(format!(
                "Typing stopped after “{done}”, the person stepped in"
            ));
            return match heard {
                Ok(()) | Err(Halt::Refused(_)) => Err(Halt::LookAgain),
                Err(halt) => Err(halt),
            };
        }
        self.remember(text);
        Ok("")
    }

    /// Remembers `text` as typed, as far as no Enter came after it.
    fn remember(&mut self, text: &str) {
        self.typed += text;
        if let Some(line) = self.typed.rfind(Risk::LINE_ENDS) {
            self.typed.drain(..=line);
        }
    }
}
