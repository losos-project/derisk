//! Decouples the GPUI overlay view from the compositor session.

use crate::{SkydiveAction, SkydiveUiState};

/// Live link between the GPUI Skydive overlay and the compositor host.
pub trait Wire: Send + Sync {
    /// Returns the latest overlay state snapshot.
    fn state(&self) -> SkydiveUiState;

    /// Sends one interactive user action (Stop, mode toggle, prompt, mic).
    fn action(&self, action: SkydiveAction);

    /// Blocks until the state changes or a short poll timeout expires.
    fn wait(&self);
}
