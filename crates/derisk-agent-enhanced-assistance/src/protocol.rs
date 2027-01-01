//! Structured Enhanced Assistance step protocol and Guide-mode annotation fallback.

use derisk_enhanced_assistance::{OverlayPrimitive, Rgba};
use derisk_nearest::Nearest;
use derisk_words::t;
use serde::{Deserialize, Serialize};

/// One structured step emitted by the local vision-language model.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "step", rename_all = "snake_case")]
pub enum EnhancedAssistanceStep {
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
        /// Pixels to the right.
        #[serde(default)]
        dx: i32,
        /// Pixels down.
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

impl EnhancedAssistanceStep {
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

    /// Converts a disallowed input step in Guide mode into an annotation, in
    /// row `row` of the cards if it has no place of its own on the screen.
    #[must_use]
    pub fn to_guide_annotation(&self, row: usize) -> Option<OverlayPrimitive> {
        let row: f32 = row.nearest();
        let y = 80.0 + row * 44.0;
        match self {
            Self::Click { x, y, note, .. } => Some(OverlayPrimitive::Circle {
                x: x.nearest(),
                y: y.nearest(),
                radius: 22.0,
                color: Some(Rgba::accent()),
                label: Some(note.clone().unwrap_or_else(|| t!("Click here").into())),
            }),
            Self::Scroll { x, y, dy, note, .. } => Some(text_card(
                x.nearest(),
                y.nearest(),
                note.clone().unwrap_or_else(|| {
                    if *dy >= 0 {
                        t!("Scroll down here")
                    } else {
                        t!("Scroll up here")
                    }
                    .into()
                }),
            )),
            Self::Type { text, note } => Some(text_card(
                48.0,
                y,
                note.clone().unwrap_or_else(|| t!("Type: %{text}", text)),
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
                    y,
                    note.clone().unwrap_or_else(|| t!("Press %{chord}", chord)),
                ))
            }
            Self::Act {
                element,
                action,
                note,
                ..
            } => Some(text_card(
                48.0,
                y,
                note.clone()
                    .unwrap_or_else(|| t!("Perform %{action} on #%{element}", action, element)),
            )),
            Self::OverlaySet { .. } | Self::OverlayClear | Self::Done { .. } => None,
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
