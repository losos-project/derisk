//! The pieces of the live protocol: what an agent may do to an element,
//! the input it may inject, and the nodes a client publishes.

use serde::{Deserialize, Serialize};

use derisk_geom::geom::Rect;

/// An action on an accessibility element.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ElementAction {
    /// Activate it (press a button, toggle a checkbox).
    Click,
    /// Give it keyboard focus.
    Focus,
    /// Replace a text field's contents with `value`.
    SetValue,
    /// Step a slider or spin box up.
    Increment,
    /// Step it down.
    Decrement,
    /// Open a menu or disclosure.
    Expand,
    /// Close it.
    Collapse,
    /// Scroll so it is visible.
    ScrollIntoView,
    /// Scroll its content up.
    ScrollUp,
    /// Scroll its content down.
    ScrollDown,
}

/// A mouse button for [`InputEvent`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MouseButton {
    /// Left.
    #[default]
    Left,
    /// Right.
    Right,
    /// Middle.
    Middle,
}

/// One injected input event. Coordinates are logical screen pixels, as in
/// element bounds and screenshots.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum InputEvent {
    /// Move the pointer.
    Move {
        /// X.
        x: i32,
        /// Y.
        y: i32,
    },
    /// Move, then click.
    Click {
        /// X.
        x: i32,
        /// Y.
        y: i32,
        /// Button.
        #[serde(default)]
        button: MouseButton,
        /// 2 for a double click.
        #[serde(default = "one")]
        count: u8,
    },
    /// Press a button where the pointer is (start of a drag).
    Press {
        /// Button.
        #[serde(default)]
        button: MouseButton,
    },
    /// Release it.
    Release {
        /// Button.
        #[serde(default)]
        button: MouseButton,
    },
    /// Scroll where the pointer is, in pixels; positive is down and right.
    Scroll {
        /// Horizontal.
        #[serde(default)]
        dx: i32,
        /// Vertical.
        #[serde(default)]
        dy: i32,
    },
    /// A key chord such as `ctrl+s`, `super+space`, `enter` or `f5`.
    Key {
        /// The chord.
        key: String,
    },
    /// Type text.
    Text {
        /// The text.
        text: String,
    },
}

fn one() -> u8 {
    1
}

/// A node in [`LiveRequest::RegisterTree`].
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct TreeNode {
    /// ID, unique within the window, below 2^62.
    pub id: u64,
    /// Role, as in `tree` output (`button`, `label`, `text_input`, ...).
    pub role: String,
    /// Accessible name.
    #[serde(default)]
    pub name: String,
    /// Current value.
    #[serde(default)]
    pub value: Option<String>,
    /// Bounds in screen coordinates.
    #[serde(default)]
    pub bounds: Option<Rect>,
    /// Child node IDs, in reading order.
    #[serde(default)]
    pub children: Vec<u64>,
    /// Actions it supports.
    #[serde(default)]
    pub actions: Vec<ElementAction>,
    /// Whether it has keyboard focus.
    #[serde(default)]
    pub focused: bool,
    /// Checked state.
    #[serde(default)]
    pub toggled: Option<bool>,
    /// Whether it is disabled.
    #[serde(default)]
    pub disabled: bool,
}
