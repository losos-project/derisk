//! Asynchronous Enhanced Assistance IPC event types and screenshot frames.

use derisk_enhanced_assistance::{ActionSpeed, EnhancedAssistanceMode, PromptSource};
use serde_json::Value;

/// A redacted, overlay-free desktop screenshot returned by `derisk`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScreenshotFrame {
    /// Logical width in pixels.
    pub width: u32,
    /// Logical height in pixels.
    pub height: u32,
    /// Base64-encoded PNG bytes, of a picture that may be smaller.
    pub png_base64: String,
}

impl ScreenshotFrame {
    /// The widest picture worth asking for: models see little more in a
    /// bigger one and take far longer over it.
    pub const WIDEST: u32 = 1280;

    /// Reads `derisk`'s reply to a `screenshot` request.
    pub(super) fn from_json(shot: &Value) -> Option<Self> {
        let side = |key: &str| shot[key].as_u64()?.try_into().ok();
        Some(Self {
            width: side("width")?,
            height: side("height")?,
            png_base64: shot["png_base64"].as_str()?.to_owned(),
        })
    }
}

/// Asynchronous Enhanced Assistance events pushed by `derisk` over the live socket.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EnhancedAssistanceEvent {
    /// Enhanced Assistance activated in `mode`.
    Started {
        /// Active mode.
        mode: EnhancedAssistanceMode,
    },
    /// Enhanced Assistance halted (Double-Esc, Stop button, hotkey, or API).
    Stopped {
        /// Reason identifier.
        reason: String,
    },
    /// User submitted a new prompt from the floating pill or voice.
    UserPrompt {
        /// Prompt text.
        text: String,
        /// Input source.
        source: PromptSource,
    },
    /// User toggled Act vs. Guide mode in the floating pill.
    ModeChanged {
        /// New active mode.
        mode: EnhancedAssistanceMode,
    },
    /// User toggled the microphone in the floating pill.
    Microphone {
        /// Whether it is on now.
        listening: bool,
    },
    /// The microphone cannot be listened to.
    MicrophoneFailed {
        /// Why.
        message: String,
    },
    /// The person is saying something.
    Hearing {
        /// What it sounds like so far.
        text: String,
    },
    /// The person took the pointer and the keyboard over, or stopped using
    /// them.
    Paused {
        /// Whether they use them.
        paused: bool,
    },
    /// The person answered what they were asked.
    Reviewed {
        /// Whether Enhanced Assistance may go on.
        allowed: bool,
    },
    /// The person changed Enhanced Assistance's settings.
    Settings {
        /// How fast it clicks and types.
        speed: ActionSpeed,
        /// What it always keeps to.
        instructions: String,
    },
}

impl EnhancedAssistanceEvent {
    /// Parses a JSON-line event pushed by `derisk`.
    #[must_use]
    pub fn from_json(value: &Value) -> Option<Self> {
        match value.get("event")?.as_str()? {
            "enhanced_assistance_started" => Some(Self::Started {
                mode: serde_json::from_value(value.get("mode")?.clone()).ok()?,
            }),
            "enhanced_assistance_stopped" => Some(Self::Stopped {
                reason: value.get("reason")?.as_str()?.to_owned(),
            }),
            "enhanced_assistance_user_prompt" => Some(Self::UserPrompt {
                text: value.get("text")?.as_str()?.to_owned(),
                source: value
                    .get("source")
                    .and_then(|v| serde_json::from_value(v.clone()).ok())
                    .unwrap_or(PromptSource::Text),
            }),
            "enhanced_assistance_microphone" => Some(Self::Microphone {
                listening: value.get("listening")?.as_bool()?,
            }),
            "enhanced_assistance_mode_changed" => Some(Self::ModeChanged {
                mode: serde_json::from_value(value.get("mode")?.clone()).ok()?,
            }),
            "enhanced_assistance_paused" => Some(Self::Paused {
                paused: value.get("paused")?.as_bool()?,
            }),
            "enhanced_assistance_reviewed" => Some(Self::Reviewed {
                allowed: value.get("allowed")?.as_bool()?,
            }),
            "enhanced_assistance_settings" => Some(Self::Settings {
                speed: ActionSpeed::parse(value.get("speed")?.as_str()?)?,
                instructions: value.get("instructions")?.as_str()?.to_owned(),
            }),
            _ => None,
        }
    }
}
