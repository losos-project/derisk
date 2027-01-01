//! Why something could not be had from the internet.

/// What went wrong, with the server it went wrong at.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Fault {
    /// There is no way to it.
    #[error("{0} could not be reached: {1}")]
    Unreachable(String, String),
    /// It answered with an error.
    #[error("{0} refused, with error {1}")]
    Refused(String, u16),
    /// Its answer was not one this reads.
    #[error("the answer of {0} could not be read")]
    Unread(String),
}

impl Fault {
    /// Whether it says that there is no such thing, which is an answer.
    #[must_use]
    pub const fn is_absence(&self) -> bool {
        matches!(self, Self::Refused(_, 404 | 410))
    }
}
