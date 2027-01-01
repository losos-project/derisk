//! How a question and its answer cross from one program to the other.

use alloc::string::String;

use serde::{Serialize, de::DeserializeOwned};

/// What is written as one line of JSON.
pub trait Line: Serialize + DeserializeOwned {
    /// It, as one line.
    ///
    /// # Errors
    /// When it cannot be written as JSON.
    fn line(&self) -> serde_json::Result<String> {
        serde_json::to_string(self)
    }

    /// Reads what [`Line::line`] wrote.
    ///
    /// # Errors
    /// When `line` is something else.
    fn read(line: &str) -> serde_json::Result<Self> {
        serde_json::from_str(line)
    }
}

impl Line for crate::Answer {}
impl Line for crate::Offer {}
impl Line for crate::Printing {}
impl Line for crate::Printout {}
impl Line for crate::Question {}
/// The ID of what was picked.
impl Line for String {}
