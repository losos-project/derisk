//! What the person can ask the Pixel to do.

/// Something the person asks the Pixel to do.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Act {
    /// Download Android and make the Pixel.
    SetUp,
    /// Start the Pixel.
    Start,
    /// Stop the Pixel.
    Stop,
    /// Open the Pixel's own screen in a window.
    Phone,
}

impl Act {
    /// What the action bar says while it runs.
    #[must_use]
    pub const fn doing(self) -> &'static str {
        match self {
            Self::SetUp => "Setting Android up",
            Self::Start => "Starting the Pixel",
            Self::Stop => "Stopping the Pixel",
            Self::Phone => "Opening the phone's screen",
        }
    }
}
