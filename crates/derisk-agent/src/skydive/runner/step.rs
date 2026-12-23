//! One step of the model's reply, on the desktop.

use derisk_skydive::{OverlayPrimitive, SkydiveMode};

use crate::skydive::{
    desktop::{DesktopClient, DesktopError},
    protocol::SkydiveStep,
    runner::SkydiveRunner,
    vlm::VlmClient,
};

impl<D: DesktopClient, V: VlmClient> SkydiveRunner<'_, D, V> {
    /// Carries `step` out, and says what became of it if not just that.
    /// `shown` is what guide mode drew for the steps before it.
    pub(super) fn execute_step(
        &self,
        step: SkydiveStep,
        shown: &mut Vec<OverlayPrimitive>,
    ) -> Result<&'static str, DesktopError> {
        if self.mode == SkydiveMode::Guide && step.is_synthetic_input() {
            let drawing = step.to_guide_annotation(shown.len());
            let Some(drawing) = drawing.filter(|_| self.config.guide_converts_input) else {
                return Ok(": blocked, in guide mode");
            };
            shown.push(drawing);
            self.desktop.overlay_set(shown.clone())?;
            return Ok(": shown to the person, in guide mode");
        }
        if let Some(events) = step.to_ipc_input_events() {
            self.desktop.input(events)?;
            return Ok("");
        }
        match step {
            SkydiveStep::OverlaySet { primitives, .. } => self.desktop.overlay_set(primitives)?,
            SkydiveStep::OverlayClear => self.desktop.overlay_clear()?,
            SkydiveStep::Act {
                element,
                action,
                value,
                ..
            } => self.desktop.act(element, &action, value.as_deref())?,
            SkydiveStep::Done {
                card: Some(card), ..
            } => self.desktop.overlay_set(vec![card])?,
            _ => {}
        }
        Ok("")
    }
}
