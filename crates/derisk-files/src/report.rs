//! What Files says about the last action.

use derisk_words::t;
use std::io;

use mcsapi_ui::{Context as _, DocLink, Error};

use crate::FilesApp;

/// The documentation section that explains why Files could not open or
/// change something.
pub(crate) fn doc() -> DocLink {
    DocLink::new("troubleshooting").section("files-could-not-open-or-change-something")
}

impl FilesApp {
    /// The latest status or error message.
    #[must_use]
    pub fn status(&self) -> Option<&str> {
        self.status.as_deref()
    }

    /// The error the app is showing, with its causes and documentation.
    #[must_use]
    pub fn error(&self) -> Option<&Error> {
        self.error.as_ref()
    }

    /// Shows `error` in a dialog until the next action or until "OK"; the
    /// status line carries its message too.
    pub(crate) fn fail(&mut self, error: Error) {
        self.status = Some(error.to_string());
        self.error = Some(error);
    }

    /// Shows how a change to the files went.
    pub(crate) fn report(&mut self, result: io::Result<Option<String>>) {
        self.error = None;
        match result.context(t!("Could not change the files")).doc(doc()) {
            Ok(Some(message)) => self.status = Some(message),
            Ok(None) => self.status = None,
            Err(error) => self.fail(error),
        }
    }
}
