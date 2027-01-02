//! What the person can ask a system to do.

use crate::Guest;
use derisk_words::t;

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
    /// What the page says while it runs.
    #[must_use]
    pub fn doing(self, guest: Guest) -> String {
        let machine = match guest {
            Guest::Android => t!("the Pixel"),
            _ => guest.name(),
        };
        match self {
            Self::SetUp => t!("Setting %{name} up", name = guest.name()),
            Self::Start => t!("Starting %{machine}", machine),
            Self::Stop => t!("Stopping %{machine}", machine),
            Self::Screen if matches!(guest, Guest::Ubuntu | Guest::Fedora) => {
                t!("Opening %{machine}'s terminal", machine)
            }
            Self::Screen => t!("Opening %{machine}'s screen", machine),
            Self::Choose => t!("Asking which system to use").to_owned(),
        }
    }

    /// What it says once done, if the page does not show it anyway.
    #[must_use]
    pub fn done(self, guest: Guest) -> String {
        match self {
            // The page shows how far it is.
            Self::SetUp => String::new(),
            Self::Screen => self.doing(guest),
            Self::Start => t!("%{machine} is running", machine = guest.machine()),
            Self::Stop => t!("%{machine} is off", machine = guest.machine()),
            Self::Choose => t!("Answer the notification to go on").to_owned(),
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
