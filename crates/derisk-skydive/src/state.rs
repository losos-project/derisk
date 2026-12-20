//! Shared Skydive overlay UI state, hit-region calculation, and actions.

use derisk_geom::geom::Rect;
use serde::{Deserialize, Serialize};

use crate::{OverlayPrimitive, SkydiveMode};

/// How a user prompt arrived during a Skydive session.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PromptSource {
    /// Typed into the floating control pill.
    Text,
    /// Transcribed from local voice input.
    Voice,
}

/// Interactive actions sent from the GPUI overlay back to the compositor host.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SkydiveAction {
    /// User clicked the prominent Stop button.
    Stop,
    /// User submitted a prompt from the floating pill.
    SubmitPrompt {
        /// Prompt text.
        text: String,
        /// Input source.
        source: PromptSource,
    },
    /// User toggled between Act and Guide modes.
    SetMode(SkydiveMode),
    /// User toggled the local microphone capture button.
    ToggleMic,
}

/// Snapshot of what the Skydive GPUI overlay draws on the current frame.
#[derive(Clone, Debug, PartialEq)]
pub struct SkydiveUiState {
    /// Whether Skydive is currently active.
    pub active: bool,
    /// Active operating mode (Act vs. Guide).
    pub mode: SkydiveMode,
    /// Short live status text shown in the floating pill.
    pub status: String,
    /// Whether local microphone capture is currently active.
    pub mic_listening: bool,
    /// Logical output size (width, height).
    pub output_size: (i32, i32),
    /// Vector and text annotations rendered on the click-through canvas.
    pub primitives: Vec<OverlayPrimitive>,
}

impl Default for SkydiveUiState {
    fn default() -> Self {
        Self {
            active: false,
            mode: SkydiveMode::Act,
            status: "Ready".to_owned(),
            mic_listening: false,
            output_size: (1280, 800),
            primitives: Vec::new(),
        }
    }
}

impl SkydiveUiState {
    /// Logical rectangle of the floating control pill, centred near the bottom
    /// edge of the output.
    #[must_use]
    pub fn pill_rect(&self) -> Rect {
        let out_w = self.output_size.0.max(320);
        let out_h = self.output_size.1.max(200);
        let width = 560.min(out_w - 32).max(280);
        let height = 52;
        let x = (out_w - width) / 2;
        let y = (out_h - height - 20).max(12);
        Rect {
            x,
            y,
            w: width,
            h: height,
        }
    }

    /// Interactive hit-test rectangles reported to the compositor.
    ///
    /// Empty when inactive; contains only the floating control pill when
    /// active so every annotation and all background pixels stay click-through.
    #[must_use]
    pub fn hit_rects(&self) -> Vec<Rect> {
        if self.active {
            vec![self.pill_rect()]
        } else {
            Vec::new()
        }
    }

    /// Whether synthetic input (`input` / `act`) is permitted right now.
    ///
    /// Guide mode strictly blocks synthetic input while allowing annotations.
    #[must_use]
    pub const fn allows_synthetic_input(&self) -> bool {
        !(self.active && matches!(self.mode, SkydiveMode::Guide))
    }

    /// Replaces the current annotations, clamping each to the output bounds.
    pub fn set_primitives(&mut self, primitives: Vec<OverlayPrimitive>) {
        let (w, h) = (self.output_size.0 as f32, self.output_size.1 as f32);
        self.primitives = primitives
            .into_iter()
            .map(|p| p.clamp_to_output(w, h))
            .collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_rects_are_empty_when_inactive_and_cover_only_pill_when_active() {
        let mut state = SkydiveUiState::default();
        assert!(state.hit_rects().is_empty());

        state.active = true;
        state.output_size = (1280, 800);
        let rects = state.hit_rects();
        assert_eq!(rects.len(), 1);
        assert_eq!(
            rects[0],
            Rect {
                x: 360,
                y: 728,
                w: 560,
                h: 52
            }
        );
    }

    #[test]
    fn guide_mode_blocks_synthetic_input() {
        let mut state = SkydiveUiState::default();
        assert!(state.allows_synthetic_input());

        state.active = true;
        state.mode = SkydiveMode::Act;
        assert!(state.allows_synthetic_input());

        state.mode = SkydiveMode::Guide;
        assert!(!state.allows_synthetic_input());
    }
}
