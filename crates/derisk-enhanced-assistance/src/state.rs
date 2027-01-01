//! Shared Enhanced Assistance overlay UI state, hit-region calculation, and actions.

use derisk_geom::geom::Rect;
use derisk_nearest::Nearest;
use derisk_words::t;
use serde::{Deserialize, Serialize};

use crate::{EnhancedAssistanceMode, OverlayPrimitive, PillPlace};

/// How a user prompt arrived during an Enhanced Assistance session.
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
pub enum EnhancedAssistanceAction {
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
    SetMode(EnhancedAssistanceMode),
    /// User toggled the local microphone capture button.
    ToggleMic,
    /// User answered what the agent wants to do ([`EnhancedAssistanceUiState::review`]).
    Review {
        /// Whether it may.
        allowed: bool,
    },
    /// User is dragging the pill.
    MovePill(PillPlace),
    /// User let go of it there.
    DropPill(PillPlace),
}

/// Snapshot of what the Enhanced Assistance GPUI overlay draws on the current frame.
#[derive(Clone, Debug, PartialEq)]
pub struct EnhancedAssistanceUiState {
    /// Whether Enhanced Assistance is currently active.
    pub active: bool,
    /// Active operating mode (Act vs. Guide).
    pub mode: EnhancedAssistanceMode,
    /// Short live status text shown in the floating pill.
    pub status: String,
    /// Whether local microphone capture is currently active.
    pub mic_listening: bool,
    /// What the agent wants to do and asks the person about first.
    pub review: Option<String>,
    /// Where the person put the pill, if they moved it.
    pub pill: Option<PillPlace>,
    /// The main monitor, which the pill is on; the whole output without one.
    pub main: Option<Rect>,
    /// Logical output size (width, height).
    pub output_size: (i32, i32),
    /// Vector and text annotations rendered on the click-through canvas.
    pub primitives: Vec<OverlayPrimitive>,
}

impl Default for EnhancedAssistanceUiState {
    fn default() -> Self {
        Self {
            active: false,
            mode: EnhancedAssistanceMode::Act,
            status: t!("Ready").to_owned(),
            mic_listening: false,
            review: None,
            pill: None,
            main: None,
            output_size: (1280, 800),
            primitives: Vec::new(),
        }
    }
}

impl EnhancedAssistanceUiState {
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
        !(self.active && matches!(self.mode, EnhancedAssistanceMode::Guide))
    }

    /// The output's width and height, as annotations are measured.
    pub(crate) fn output(&self) -> (f32, f32) {
        (self.output_size.0.nearest(), self.output_size.1.nearest())
    }

    /// Replaces the current annotations, clamping each to the output bounds.
    pub fn set_primitives(&mut self, primitives: Vec<OverlayPrimitive>) {
        let (w, h) = self.output();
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
        let mut state = EnhancedAssistanceUiState::default();
        assert_eq!(state.hit_rects().len(), 0);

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
        let mut state = EnhancedAssistanceUiState::default();
        assert!(state.allows_synthetic_input());

        state.active = true;
        state.mode = EnhancedAssistanceMode::Act;
        assert!(state.allows_synthetic_input());

        state.mode = EnhancedAssistanceMode::Guide;
        assert!(!state.allows_synthetic_input());
    }
}
