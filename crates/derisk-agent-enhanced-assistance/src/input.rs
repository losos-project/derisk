//! What a step does to the desktop, in derisk's own words, and in a
//! person's.

use derisk_words::t;
use serde_json::{Value, json};

use crate::protocol::EnhancedAssistanceStep;

impl EnhancedAssistanceStep {
    /// The events of derisk's `input` request that carry the step out, when
    /// it is a step for the pointer or the keyboard.
    #[must_use]
    pub fn to_ipc_input_events(&self) -> Option<Vec<Value>> {
        match self {
            Self::Click { x, y, button, .. } => {
                let button = button.as_deref().unwrap_or("left");
                Some(vec![
                    json!({"type": "click", "x": x, "y": y, "button": button}),
                ])
            }
            Self::Type { text, .. } => Some(vec![json!({"type": "text", "text": text})]),
            // derisk scrolls whatever is under the pointer.
            Self::Scroll { x, y, dx, dy, .. } => Some(vec![
                json!({"type": "move", "x": x, "y": y}),
                json!({"type": "scroll", "dx": dx, "dy": dy}),
            ]),
            Self::Key {
                name, modifiers, ..
            } => Some(vec![
                json!({"type": "key", "key": Self::chord(modifiers, name)}),
            ]),
            _ => None,
        }
    }

    /// What the step does, to show the person and to remind the model.
    #[must_use]
    pub fn said(&self) -> String {
        match self {
            Self::Click { x, y, note, .. } => {
                Self::noted(note.as_deref(), || t!("Clicking at %{x},%{y}", x, y))
            }
            Self::Type { text, note } => {
                Self::noted(note.as_deref(), || t!("Typing %{text}", text))
            }
            Self::Scroll { dy, note, .. } => Self::noted(note.as_deref(), || {
                if *dy < 0 {
                    t!("Scrolling up")
                } else {
                    t!("Scrolling down")
                }
                .to_owned()
            }),
            Self::Key {
                name,
                modifiers,
                note,
            } => Self::noted(note.as_deref(), || {
                t!("Pressing %{name}", name = Self::chord(modifiers, name))
            }),
            Self::Act {
                element,
                action,
                note,
                ..
            } => Self::noted(note.as_deref(), || {
                t!("%{action} on #%{element}", action, element)
            }),
            Self::OverlaySet { status, .. } => {
                Self::noted(status.as_deref(), || t!("Showing you where").to_owned())
            }
            Self::OverlayClear => t!("Clearing the drawings").to_owned(),
            Self::Done { summary, .. } => summary.clone(),
        }
    }

    /// The key and what is held with it, as derisk's `input` takes them.
    pub(super) fn chord(modifiers: &[String], key: &str) -> String {
        let held = modifiers.iter().map(String::as_str);
        held.chain([key]).collect::<Vec<_>>().join("+")
    }

    fn noted(note: Option<&str>, otherwise: impl FnOnce() -> String) -> String {
        note.filter(|note| !note.trim().is_empty())
            .map_or_else(otherwise, str::to_owned)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::EnhancedAssistanceStep;

    fn sent(step: Value) -> Vec<Value> {
        let step: EnhancedAssistanceStep = serde_json::from_value(step).expect("a step");
        step.to_ipc_input_events().expect("an input step")
    }

    #[test]
    fn a_shortcut_is_one_chord() {
        assert_eq!(
            sent(json!({"step": "key", "name": "s", "modifiers": ["ctrl", "shift"]})),
            [json!({"type": "key", "key": "ctrl+shift+s"})]
        );
        assert_eq!(
            sent(json!({"step": "key", "name": "enter"})),
            [json!({"type": "key", "key": "enter"})]
        );
    }

    #[test]
    fn typing_and_scrolling_speak_derisks_protocol() {
        assert_eq!(
            sent(json!({"step": "type", "text": "hi"})),
            [json!({"type": "text", "text": "hi"})]
        );
        assert_eq!(
            sent(json!({"step": "scroll", "x": 5, "y": 6, "dy": 300})),
            [
                json!({"type": "move", "x": 5, "y": 6}),
                json!({"type": "scroll", "dx": 0, "dy": 300}),
            ]
        );
    }
}
