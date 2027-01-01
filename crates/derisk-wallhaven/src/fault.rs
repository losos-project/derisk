//! What can go wrong, in words for the person who searched.

use derisk_words::t;

/// Why Wallhaven gave no picture.
#[derive(Debug, thiserror::Error)]
pub enum Fault {
    /// It takes 45 questions a minute from one address.
    #[error("{}", t!("Wallhaven has had too many searches from here. Try again in a minute."))]
    TooMany,
    /// It answered with an error.
    #[error("{}", t!("Wallhaven refused, with error %{code}.", code = .0))]
    Refused(u16),
    /// There is no way to it.
    #[error("{}", t!("Wallhaven could not be reached."))]
    Unreachable(#[source] ureq::Error),
    /// Its answer was not one this knows.
    #[error("{}", t!("Wallhaven's answer could not be read."))]
    Unread,
    /// The picture could not be decoded.
    #[error("{}", t!("That picture could not be opened."))]
    Picture(#[from] derisk_decode::Fault),
    /// The picture could not be written to the folder.
    #[error("{}", t!("The picture could not be saved: %{reason}", reason = .0))]
    Save(String),
}

impl From<ureq::Error> for Fault {
    fn from(error: ureq::Error) -> Self {
        match error {
            ureq::Error::StatusCode(429) => Self::TooMany,
            ureq::Error::StatusCode(code) => Self::Refused(code),
            error => Self::Unreachable(error),
        }
    }
}
