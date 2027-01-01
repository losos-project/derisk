//! The event lines Enhanced Assistance's agent hears.

use derisk_enhanced_assistance::{EnhancedAssistanceMode, PromptSource};
use derisk_settings_model::EnhancedAssistancePrefs;
use serde_json::{Value, json};

/// Makes them, each by the name of its event.
pub enum EventLine {}

impl EventLine {
    /// Formats an `enhanced_assistance_started` event line.
    #[must_use]
    pub fn started(mode: EnhancedAssistanceMode) -> Value {
        json!({"event": "enhanced_assistance_started", "mode": mode})
    }

    /// Formats an `enhanced_assistance_stopped` event line.
    #[must_use]
    pub fn stopped(reason: &str) -> Value {
        json!({"event": "enhanced_assistance_stopped", "reason": reason})
    }

    /// Formats an `enhanced_assistance_user_prompt` event line.
    #[must_use]
    pub fn user_prompt(text: &str, source: PromptSource) -> Value {
        json!({"event": "enhanced_assistance_user_prompt", "text": text, "source": source})
    }

    /// Formats an `enhanced_assistance_mode_changed` event line.
    #[must_use]
    pub fn mode_changed(mode: EnhancedAssistanceMode) -> Value {
        json!({"event": "enhanced_assistance_mode_changed", "mode": mode})
    }

    /// Formats an `enhanced_assistance_microphone` event line.
    #[must_use]
    pub fn microphone(listening: bool) -> Value {
        json!({"event": "enhanced_assistance_microphone", "listening": listening})
    }

    /// Formats an `enhanced_assistance_paused` event line: the person took the pointer and
    /// the keyboard over, or gave them back.
    #[must_use]
    pub fn paused(paused: bool) -> Value {
        json!({"event": "enhanced_assistance_paused", "paused": paused})
    }

    /// Formats an `enhanced_assistance_reviewed` event line.
    #[must_use]
    pub fn reviewed(allowed: bool) -> Value {
        json!({"event": "enhanced_assistance_reviewed", "allowed": allowed})
    }

    /// Formats an `enhanced_assistance_settings` event line.
    #[must_use]
    pub fn settings(prefs: &EnhancedAssistancePrefs) -> Value {
        json!({
            "event": "enhanced_assistance_settings",
            "speed": prefs.speed.as_str(),
            "instructions": prefs.instructions,
        })
    }
}
