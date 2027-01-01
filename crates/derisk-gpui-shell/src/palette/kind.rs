//! What a row of the palette stands for, and so what can be done with it.

/// What a row stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// One thing to run.
    One,
    /// More rows, which it opens.
    Group,
    /// A notification, which can be dismissed.
    Notification,
}
