//! What is known of a setting that some systems do not have.

/// Where a setting stands, as far as it has been read.
#[derive(Debug, Default)]
pub(crate) enum Found<T> {
    /// It has not been read yet.
    #[default]
    Unread,
    /// This system does not have it.
    Missing,
    /// It stands so.
    Is(T),
}

impl<T> Found<T> {
    /// Where it stands, when that has been read and it is there.
    pub(crate) const fn get(&self) -> Option<&T> {
        match self {
            Self::Is(status) => Some(status),
            Self::Unread | Self::Missing => None,
        }
    }
}

impl<T> From<Option<T>> for Found<T> {
    /// What reading it gave: `None` on a system without it.
    fn from(read: Option<T>) -> Self {
        read.map_or(Self::Missing, Self::Is)
    }
}
