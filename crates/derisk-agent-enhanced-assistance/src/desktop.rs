//! The desktop as Enhanced Assistance's loop uses it.

use std::{fmt, time::Duration};

use derisk_enhanced_assistance::OverlayPrimitive;
use serde_json::Value;

use crate::events::{EnhancedAssistanceEvent, ScreenshotFrame};

/// Why the desktop did not do something.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DesktopError {
    /// It said no to this one request.
    Refused(String),
    /// It cannot be asked anything any more.
    Gone(String),
}

impl fmt::Display for DesktopError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (Self::Refused(why) | Self::Gone(why)) = self;
        f.write_str(why)
    }
}

impl From<DesktopError> for String {
    fn from(error: DesktopError) -> Self {
        error.to_string()
    }
}

/// Desktop control surface used by `EnhancedAssistanceRunner`.
pub trait DesktopClient {
    /// Shows `text` in the control pill, and whether the microphone is on
    /// when that changed.
    ///
    /// # Errors
    /// When the desktop refuses or is gone.
    fn status(&self, text: &str, listening: Option<bool>) -> Result<(), DesktopError>;
    /// Replaces visible overlay annotations.
    ///
    /// # Errors
    /// When the desktop refuses or is gone.
    fn overlay_set(&self, primitives: Vec<OverlayPrimitive>) -> Result<(), DesktopError>;
    /// Clears all overlay annotations.
    ///
    /// # Errors
    /// When the desktop refuses or is gone.
    fn overlay_clear(&self) -> Result<(), DesktopError>;
    /// Captures a redacted screenshot without the overlay, at most `fit`
    /// pixels wide and high.
    ///
    /// # Errors
    /// When the desktop refuses or is gone.
    fn screenshot_clean(&self, fit: u32) -> Result<ScreenshotFrame, DesktopError>;
    /// Fetches the current AccessKit accessibility tree, without the secrets
    /// a screenshot has black if it is to `leave` this computer.
    ///
    /// # Errors
    /// When the desktop refuses or is gone.
    fn tree(&self, leave: bool) -> Result<Value, DesktopError>;
    /// Injects synthetic pointer/keyboard events.
    ///
    /// # Errors
    /// When the desktop refuses or is gone.
    fn input(&self, events: Vec<Value>) -> Result<(), DesktopError>;
    /// Performs an AccessKit element action.
    ///
    /// # Errors
    /// When the desktop refuses or is gone.
    fn act(&self, element: u64, action: &str, value: Option<&str>) -> Result<(), DesktopError>;
    /// Asks the person in the pill whether to go on with `what`, or takes
    /// the question back. [`EnhancedAssistanceEvent::Reviewed`] is the answer.
    ///
    /// # Errors
    /// When the desktop refuses or is gone.
    fn review(&self, what: Option<&str>) -> Result<(), DesktopError>;
    /// Stops Enhanced Assistance.
    ///
    /// # Errors
    /// When the desktop refuses or is gone.
    fn stop(&self) -> Result<(), DesktopError>;
    /// The next thing that happened, waiting up to `patience` for one.
    fn next_event(&self, patience: Duration) -> Option<EnhancedAssistanceEvent>;
}
