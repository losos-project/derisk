//! Updates that are downloading.

use serde::{Deserialize, Serialize};

/// What an update is of.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Updated {
    /// The operating system.
    System,
    /// Apps.
    Apps,
}

impl Updated {
    /// What the menu under its icon says.
    #[must_use]
    pub fn downloading(self) -> &'static str {
        match self {
            Self::System => "Downloading a system update",
            Self::Apps => "Downloading app updates",
        }
    }
}

/// An update on its way to this computer.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Update {
    /// What it is of.
    pub of: Updated,
    /// How much of it is here, 0 to 100, once that is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub percent: Option<u8>,
}

impl Update {
    /// The words a screen reader gives it.
    #[must_use]
    pub fn label(&self) -> String {
        let downloading = self.of.downloading();
        match self.percent {
            Some(percent) => format!("{downloading}: {percent}%"),
            None => downloading.to_owned(),
        }
    }
}
