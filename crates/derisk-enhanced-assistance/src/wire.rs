//! Decouples the GPUI overlay view from the compositor session.

use crate::{EnhancedAssistanceAction, EnhancedAssistanceUiState};

/// Live link between the GPUI Enhanced Assistance overlay and the compositor host.
pub trait Wire: Send + Sync {
    /// Returns the latest overlay state snapshot.
    fn state(&self) -> EnhancedAssistanceUiState;

    /// Sends one interactive user action (Stop, mode toggle, prompt, mic).
    fn action(&self, action: EnhancedAssistanceAction);

    /// Blocks until the state changes or a short poll timeout expires.
    fn wait(&self);
}
