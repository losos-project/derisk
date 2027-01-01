//! What the app is told.

use serde::{Deserialize, Serialize};

/// What the person picked.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Answer {
    /// The addresses of the files or folders.
    pub uris: Vec<String>,
    /// Each choice's ID, and the ID of the option that was chosen.
    pub choices: Vec<(String, String)>,
    /// The filter that was on, by its place in the request.
    pub filter: usize,
    /// Whether the app may change what it was given.
    pub writable: bool,
}

impl Answer {
    /// The answer as one line.
    ///
    /// # Errors
    /// When it cannot be written as JSON.
    pub fn line(&self) -> serde_json::Result<String> {
        serde_json::to_string(self)
    }

    /// Reads what [`Answer::line`] wrote.
    ///
    /// # Errors
    /// When `line` is no answer.
    pub fn read(line: &str) -> serde_json::Result<Self> {
        serde_json::from_str(line)
    }
}
