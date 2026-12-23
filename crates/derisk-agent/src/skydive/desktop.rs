//! The desktop as Skydive's loop uses it.

use std::fmt;

use derisk_skydive::OverlayPrimitive;
use serde_json::Value;

use crate::skydive::events::{ScreenshotFrame, SkydiveEvent};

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

/// Desktop control surface used by `SkydiveRunner`.
pub trait DesktopClient {
    /// Shows `text` in the control pill, and whether the microphone is on
    /// when that changed.
    fn status(&self, text: &str, listening: Option<bool>) -> Result<(), DesktopError>;
    /// Replaces visible overlay annotations.
    fn overlay_set(&self, primitives: Vec<OverlayPrimitive>) -> Result<(), DesktopError>;
    /// Clears all overlay annotations.
    fn overlay_clear(&self) -> Result<(), DesktopError>;
    /// Captures a redacted screenshot with `exclude_overlay: true`.
    fn screenshot_clean(&self) -> Result<ScreenshotFrame, DesktopError>;
    /// Fetches the current AccessKit accessibility tree.
    fn tree(&self) -> Result<Value, DesktopError>;
    /// Injects synthetic pointer/keyboard events.
    fn input(&self, events: Vec<Value>) -> Result<(), DesktopError>;
    /// Performs an AccessKit element action.
    fn act(&self, element: u64, action: &str, value: Option<&str>) -> Result<(), DesktopError>;
    /// Drains any pending asynchronous Skydive events.
    fn poll_events(&self) -> Vec<SkydiveEvent>;
}
