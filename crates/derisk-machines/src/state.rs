//! How far a machine is: what its QEMU says of it, whether its guest agent
//! has answered, and the two put into a word for a person.

use derisk_words::t;

/// Whether a machine runs, as its QEMU reports it.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum State {
    /// Running.
    Running,
    /// Paused by a program or a person; it holds its memory but runs nothing.
    Paused,
    /// Not running.
    #[default]
    Off,
    /// Suspended by the guest itself (suspend to RAM).
    Suspended,
}

impl State {
    /// Of a machine that runs, from the word its keeper has for how.
    #[must_use]
    pub fn of_running(word: &str) -> State {
        match word {
            "paused" => State::Paused,
            "suspended" => State::Suspended,
            _ => State::Running,
        }
    }

    /// Whether the machine has a QEMU process, and so can have windows.
    #[must_use]
    pub fn is_active(self) -> bool {
        matches!(self, State::Running | State::Paused | State::Suspended)
    }
}

/// A machine's guest agent, as QEMU sees its channel. The guest opens the
/// channel once its agent runs, which is some way into its boot.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum Agent {
    /// The machine has no channel for one.
    #[default]
    None,
    /// Nothing in the guest has opened the channel (yet).
    Silent,
    /// The guest's agent is there.
    Connected,
}

impl Agent {
    /// From a definition's `<devices>`. libvirt, on an older LosOS,
    /// notes in it whether the guest has its end of each channel open. The
    /// keeper says so when it is asked.
    pub(crate) fn from_devices(devices: roxmltree::Node<'_, '_>) -> Self {
        devices
            .children()
            .filter(|n| n.has_tag_name("channel"))
            .flat_map(|channel| channel.children())
            .find(|n| n.attribute("name") == Some("org.qemu.guest_agent.0"))
            .map_or(Self::None, |target| match target.attribute("state") {
                Some("connected") => Self::Connected,
                _ => Self::Silent,
            })
    }
}

/// How far along a machine is, as a list of machines says it.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum Phase {
    /// Not running.
    #[default]
    Off,
    /// Told to start, or booting: nothing can open in it yet.
    Starting,
    /// Up, and ready for apps.
    Running,
    /// Paused by a program or a person.
    Paused,
    /// Suspended by the guest itself.
    Suspended,
    /// It could not start.
    Failed,
}

impl Phase {
    /// The phase of a machine in `state` whose guest agent is `silent`.
    #[must_use]
    pub fn new(state: State, silent: bool) -> Self {
        match state {
            State::Running if silent => Self::Starting,
            State::Running => Self::Running,
            State::Paused => Self::Paused,
            State::Suspended => Self::Suspended,
            State::Off => Self::Off,
        }
    }

    /// The word for it.
    #[must_use]
    pub fn describe(self) -> &'static str {
        match self {
            Self::Off => t!("Off"),
            Self::Starting => t!("Starting"),
            Self::Running => t!("Running"),
            Self::Paused => t!("Paused"),
            Self::Suspended => t!("Suspended"),
            Self::Failed => t!("Failed"),
        }
    }
}

#[cfg(test)]
mod tests;
