//! What a click on the bar asks the session to do.

use serde::{Deserialize, Serialize};

/// A step of dragging the focused window by its title.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Drag {
    /// The press that starts it.
    Start,
    /// The pointer moved with the button held.
    Move,
    /// The button was let go.
    End,
}

/// One thing the person did on the bar. The panel sends these, not the
/// shell's own actions, so a client that talks to the socket can ask for no
/// more than the bar itself offers.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "press", rename_all = "snake_case")]
pub enum Press {
    /// Show or hide the overview.
    Overview,
    /// Open the command palette.
    Search,
    /// Show or hide the on-screen keyboard.
    Keyboard,
    /// Close a window.
    Close {
        /// The window.
        window: u64,
    },
    /// Minimize a window.
    Minimize {
        /// The window.
        window: u64,
    },
    /// Maximize a window, or restore it.
    Maximize {
        /// The window.
        window: u64,
    },
    /// Bring a window forward.
    Focus {
        /// The window.
        window: u64,
    },
    /// Open Settings on the person's calendars.
    Calendars,
    /// Open the Machines app.
    Machines,
    /// Open the page of an indicator, if it has one.
    Indicator {
        /// The indicator.
        id: String,
    },
    /// Open the palette on the failed services.
    Failed,
    /// Open the palette on the conversation with the agent.
    Agent,
    /// Activate a tray item, or one entry of its menu.
    Tray {
        /// The item.
        id: String,
        /// The menu entry, when one was picked.
        item: Option<String>,
    },
    /// Pick an entry of a window's menu.
    Menu {
        /// The window.
        window: u64,
        /// The entry.
        item: String,
    },
    /// Drag the focused window by its title, at screen coordinates.
    Title {
        /// Which step.
        drag: Drag,
        /// Pointer position, x.
        x: i32,
        /// Pointer position, y.
        y: i32,
    },
}

impl Press {
    /// The request line that sends this press.
    ///
    /// # Panics
    ///
    /// Never: every field is plain data.
    #[must_use]
    pub fn request(&self) -> String {
        let press = serde_json::to_value(self).expect("a press is plain data");
        serde_json::json!({"method": "press", "press": press}).to_string()
    }
}
