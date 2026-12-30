//! What the person can ask a system to do.

use crate::Guest;

/// Something the person asks a system to do.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Act {
    /// Download it and set it up.
    SetUp,
    /// Start it.
    Start,
    /// Stop it.
    Stop,
    /// Open its own screen in a window.
    Screen,
    /// Ask again which system to use, macOS or what may run in its place.
    Choose,
}

impl Act {
    /// What the action bar says while it runs.
    #[must_use]
    pub fn doing(self, guest: Guest) -> String {
        let machine = match guest {
            Guest::Android => "the Pixel",
            _ => guest.name(),
        };
        match self {
            Self::SetUp => format!("Setting {} up", guest.name()),
            Self::Start => format!("Starting {machine}"),
            Self::Stop => format!("Stopping {machine}"),
            Self::Screen if matches!(guest, Guest::Ubuntu | Guest::Fedora) => {
                format!("Opening {machine}'s terminal")
            }
            Self::Screen => format!("Opening {machine}'s screen"),
            Self::Choose => "Asking which system to use".to_owned(),
        }
    }

    /// What it says once done.
    #[must_use]
    pub fn done(self, guest: Guest) -> String {
        match self {
            Self::SetUp | Self::Screen => self.doing(guest),
            Self::Start => format!("{} is running", guest.machine()),
            Self::Stop => format!("{} is off", guest.machine()),
            Self::Choose => "Answer the notification to go on".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speaks_of_the_pixel_and_of_windows() {
        assert_eq!(Act::Start.doing(Guest::Android), "Starting the Pixel");
        assert_eq!(Act::Stop.done(Guest::Android), "The Pixel is off");
        assert_eq!(Act::Start.done(Guest::Windows), "Windows is running");
        assert_eq!(Act::SetUp.doing(Guest::MacOs), "Setting macOS up");
        assert_eq!(
            Act::Screen.doing(Guest::Ubuntu),
            "Opening Ubuntu's terminal"
        );
    }
}
