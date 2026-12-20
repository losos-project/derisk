//! Structured Skydive step protocol and Guide-mode annotation fallback.

use derisk_skydive::{OverlayPrimitive, Rgba};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// One structured step emitted by the local vision-language model.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "step", rename_all = "snake_case")]
pub enum SkydiveStep {
    /// Click at logical screen coordinates.
    Click {
        /// Horizontal coordinate.
        x: i32,
        /// Vertical coordinate.
        y: i32,
        /// Mouse button name (defaults to left).
        #[serde(default)]
        button: Option<String>,
        /// Optional explanation shown in Guide mode.
        #[serde(default)]
        note: Option<String>,
    },
    /// Type UTF-8 text into the focused input.
    Type {
        /// Text to type.
        text: String,
        /// Optional explanation.
        #[serde(default)]
        note: Option<String>,
    },
    /// Scroll at logical screen coordinates.
    Scroll {
        /// Horizontal coordinate.
        x: i32,
        /// Vertical coordinate.
        y: i32,
        /// Horizontal scroll delta.
        #[serde(default)]
        dx: i32,
        /// Vertical scroll delta.
        #[serde(default)]
        dy: i32,
        /// Optional explanation.
        #[serde(default)]
        note: Option<String>,
    },
    /// Press a key or shortcut.
    Key {
        /// Keysym or key name.
        name: String,
        /// Active modifiers.
        #[serde(default)]
        modifiers: Vec<String>,
        /// Optional explanation.
        #[serde(default)]
        note: Option<String>,
    },
    /// Invoke an AccessKit action on a desktop element.
    Act {
        /// Element ID from `tree`.
        element: u64,
        /// Action name.
        action: String,
        /// Optional value for `set_value`.
        #[serde(default)]
        value: Option<String>,
        /// Optional explanation.
        #[serde(default)]
        note: Option<String>,
    },
    /// Replace visible overlay annotations on the click-through canvas.
    OverlaySet {
        /// Primitives to render.
        primitives: Vec<OverlayPrimitive>,
        /// Optional live status text.
        #[serde(default)]
        status: Option<String>,
    },
    /// Clear all overlay annotations.
    OverlayClear,
    /// Mark the current goal complete.
    Done {
        /// Final summary.
        summary: String,
        /// Optional final text card.
        #[serde(default)]
        card: Option<OverlayPrimitive>,
    },
}

impl SkydiveStep {
    /// Returns `true` when executing this step injects synthetic desktop input.
    #[must_use]
    pub const fn is_synthetic_input(&self) -> bool {
        matches!(
            self,
            Self::Click { .. }
                | Self::Type { .. }
                | Self::Scroll { .. }
                | Self::Key { .. }
                | Self::Act { .. }
        )
    }

    /// Converts a disallowed input step in Guide mode into an annotation.
    #[must_use]
    pub fn to_guide_annotation(&self) -> Option<OverlayPrimitive> {
        match self {
            Self::Click { x, y, note, .. } => Some(OverlayPrimitive::Circle {
                x: *x as f32,
                y: *y as f32,
                radius: 22.0,
                color: Some(Rgba::accent()),
                label: Some(note.clone().unwrap_or_else(|| "Click here".into())),
            }),
            Self::Scroll { x, y, dy, note, .. } => Some(text_card(
                *x as f32,
                *y as f32,
                note.clone().unwrap_or_else(|| {
                    if *dy >= 0 {
                        "Scroll down here"
                    } else {
                        "Scroll up here"
                    }
                    .into()
                }),
            )),
            Self::Type { text, note } => Some(text_card(
                48.0,
                80.0,
                note.clone().unwrap_or_else(|| format!("Type: {text}")),
            )),
            Self::Key {
                name,
                modifiers,
                note,
            } => {
                let chord = if modifiers.is_empty() {
                    name.clone()
                } else {
                    format!("{}+{name}", modifiers.join("+"))
                };
                Some(text_card(
                    48.0,
                    80.0,
                    note.clone().unwrap_or_else(|| format!("Press {chord}")),
                ))
            }
            Self::Act {
                element,
                action,
                note,
                ..
            } => Some(text_card(
                48.0,
                80.0,
                note.clone()
                    .unwrap_or_else(|| format!("Perform {action} on #{element}")),
            )),
            Self::OverlaySet { .. } | Self::OverlayClear | Self::Done { .. } => None,
        }
    }

    /// Translates a synthetic input step into `derisk` live IPC `input` events.
    #[must_use]
    pub fn to_ipc_input_events(&self) -> Option<Vec<Value>> {
        match self {
            Self::Click { x, y, button, .. } => {
                let mut ev = json!({"type": "click", "x": x, "y": y});
                if let Some(btn) = button {
                    ev["button"] = json!(btn);
                }
                Some(vec![ev])
            }
            Self::Type { text, .. } => Some(vec![json!({"type": "type", "text": text})]),
            Self::Scroll { x, y, dx, dy, .. } => Some(vec![
                json!({"type": "scroll", "x": x, "y": y, "dx": dx, "dy": dy}),
            ]),
            Self::Key {
                name, modifiers, ..
            } => Some(vec![
                json!({"type": "key", "key": name, "modifiers": modifiers}),
            ]),
            _ => None,
        }
    }
}

fn text_card(x: f32, y: f32, text: String) -> OverlayPrimitive {
    OverlayPrimitive::TextCard {
        x,
        y,
        text,
        bg: Some(Rgba::surface()),
        fg: Some(Rgba::text()),
        max_width: Some(320.0),
    }
}
