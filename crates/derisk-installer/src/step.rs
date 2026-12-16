//! The installer's pages.

/// A page of the installer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Step {
    /// What is being installed, and from where.
    Welcome,
    /// Getting online, when the install needs it.
    Network,
    /// The disk to erase.
    Disk,
    /// Whether to ask for a PIN at startup.
    Pin,
    /// The last page before anything is erased.
    Confirm,
    /// The install's steps and output, and then Restart.
    Installing,
    /// A failed install's report.
    Report,
}

impl Step {
    /// The pages the dots count, in order.
    pub const PAGES: [Self; 5] = [
        Self::Welcome,
        Self::Network,
        Self::Disk,
        Self::Pin,
        Self::Confirm,
    ];

    /// Which dot this page is, when it has one.
    #[must_use]
    pub fn index(self) -> Option<usize> {
        Self::PAGES.iter().position(|s| *s == self)
    }
}
