//! What went wrong, in the reporter's words and in a person's.

use derisk_words::t;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// What went wrong, as the reporter's `report` request names it.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Problem {
    /// A window gave no answer to the compositor's pings.
    NotResponding {
        /// The app's ID. Never its title, which is often a document's name.
        app: String,
        /// The process behind the window.
        #[serde(default)]
        pid: Option<u32>,
        /// How long it has been silent.
        seconds: u64,
    },
    /// A unit is in the failed state.
    Failed {
        /// The unit.
        unit: String,
        /// Whether it is the person's (`systemctl --user`) or the system's.
        user: bool,
    },
    /// An app's action is still running long after it should be done.
    Stuck {
        /// The app's ID.
        app: String,
        /// The action, as the app labels it.
        action: String,
        /// How long it has been running.
        seconds: u64,
        /// The process doing it.
        #[serde(default)]
        pid: Option<u32>,
    },
}

impl Problem {
    /// The reporter's `report` request for it.
    #[must_use]
    pub fn request(&self) -> Value {
        let mut request = serde_json::to_value(self).unwrap_or_default();
        request["request"] = json!("report");
        request
    }

    /// What happened, in a line, with the app called `name`.
    #[must_use]
    pub fn summary(&self, name: &str) -> String {
        match self {
            Self::NotResponding { .. } => t!("%{name} stopped responding", name),
            Self::Failed { unit, .. } => t!("%{unit} failed", unit),
            Self::Stuck { action, .. } => {
                t!(
                    "%{name}: \u{201c}%{action}\u{201d} never finished",
                    name,
                    action
                )
            }
        }
    }
}
