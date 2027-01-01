//! One tool the model called: whether the person is asked first, and how it reads.

use derisk_words::t;
use serde_json::{Value, json};

use derisk_actions::action::Action;

/// One tool the model called, checked.
#[derive(Clone, Debug, PartialEq)]
pub enum Tool {
    /// Describe the open windows and workspaces ([`describe`](super::describe)).
    GetDesktop,
    /// List the installed apps with the IDs to open them by.
    ListApps,
    /// Open an app and wait for its window.
    OpenApp {
        /// App ID or name.
        app: String,
    },
    /// Anything else the shell does with one [`Action`]: windows,
    /// workspaces, the overview, web pages and session operations.
    Act(Action),
    /// The settings file, `key = value` per line.
    GetSettings,
    /// Change one setting.
    ChangeSetting {
        /// A settings file key.
        key: String,
        /// Its new value.
        value: String,
    },
    /// Find elements on screen by role and name (`find`).
    FindElements {
        /// Role, such as `button`.
        role: Option<String>,
        /// Part of the name.
        name: Option<String>,
        /// Only this window.
        window: Option<u64>,
    },
    /// Click an element (`act`).
    Click {
        /// Element ID from [`Tool::FindElements`].
        element: u64,
    },
    /// Type text into the focused field (`input`).
    TypeText {
        /// The text.
        text: String,
    },
    /// Press a key chord (`input`).
    PressKeys {
        /// A chord such as `ctrl+s`.
        keys: String,
    },
}

impl Tool {
    /// Whether the person is asked before it runs: anything that can
    /// change what an app holds or how the system behaves. A click or a
    /// keystroke can do anything the app can, a setting outlives the
    /// request, and a session operation ends what the person is doing.
    /// Moving windows, opening apps and pages, and looking are not asked
    /// about: they are what the person asked for and are undone at once.
    #[must_use]
    pub fn needs_approval(&self) -> bool {
        match self {
            Self::ChangeSetting { .. }
            | Self::Click { .. }
            | Self::TypeText { .. }
            | Self::PressKeys { .. } => true,
            // Opening a file hands it to whatever app is registered for
            // it, which may act on what is inside.
            Self::Act(action) => matches!(action, Action::Session { .. } | Action::Open { .. }),
            Self::GetDesktop
            | Self::ListApps
            | Self::OpenApp { .. }
            | Self::GetSettings
            | Self::FindElements { .. } => false,
        }
    }

    /// The step's line in the palette's conversation.
    #[must_use]
    pub fn label(&self) -> String {
        match self {
            Self::GetDesktop => t!("Look at the open windows").to_owned(),
            Self::ListApps => t!("Look at the installed apps").to_owned(),
            Self::OpenApp { app } => t!("Open %{app}", app),
            Self::Act(action) => action.label(),
            Self::GetSettings => t!("Read the settings").to_owned(),
            Self::ChangeSetting { key, value } => t!("Set %{key} to %{value}", key, value),
            Self::FindElements { role, name, .. } => match (role, name) {
                (_, Some(name)) => t!("Find \"%{name}\" on screen", name),
                (Some(role), None) => t!("Find every %{role} on screen", role),
                (None, None) => t!("Look at what is on screen").to_owned(),
            },
            Self::Click { element } => t!("Click element %{element}", element),
            Self::TypeText { text } => t!("Type \"%{shorten}\"", shorten = shorten(text, 40)),
            Self::PressKeys { keys } => t!("Press %{keys}", keys),
        }
    }

    /// The agent-protocol request a live tool stands for; `None` for the
    /// tools the session answers itself.
    #[must_use]
    pub fn request(&self) -> Option<Value> {
        Some(match self {
            Self::FindElements { role, name, window } => {
                let mut request = json!({"method": "find"});
                for (key, value) in [("role", role), ("name", name)] {
                    if let Some(value) = value {
                        request[key] = json!(value);
                    }
                }
                if let Some(window) = window {
                    request["window"] = json!(window);
                }
                request
            }
            Self::Click { element } => {
                json!({"method": "act", "element": element, "action": "click"})
            }
            Self::TypeText { text } => {
                json!({"method": "input", "events": [{"type": "text", "text": text}]})
            }
            Self::PressKeys { keys } => {
                json!({"method": "input", "events": [{"type": "key", "key": keys}]})
            }
            _ => return None,
        })
    }
}

fn shorten(text: &str, max: usize) -> String {
    match text.char_indices().nth(max) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    }
}
