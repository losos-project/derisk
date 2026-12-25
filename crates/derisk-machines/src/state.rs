//! How far a machine is: what libvirt says of it, whether its guest agent
//! has answered, and the two put into a word for a person.

/// Whether a machine runs, as libvirt reports it.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum State {
    /// Running, or blocked waiting on the host, which to a person is running.
    Running,
    /// Paused by libvirt or a person; it holds its memory but runs nothing.
    Paused,
    /// Asked to shut down and on its way.
    ShuttingDown,
    /// Not running.
    #[default]
    Off,
    /// Stopped because the guest crashed.
    Crashed,
    /// Suspended by the guest itself (suspend to RAM).
    Suspended,
}

impl State {
    /// From libvirt's `virDomainState`, as `virDomainGetState` returns it.
    #[must_use]
    pub fn from_libvirt(state: u32) -> State {
        // VIR_DOMAIN_NOSTATE (0) is a domain libvirt has not looked at yet,
        // which only happens to one that is starting.
        match state {
            0..=2 => State::Running,
            3 => State::Paused,
            4 => State::ShuttingDown,
            6 => State::Crashed,
            7 => State::Suspended,
            _ => State::Off,
        }
    }

    /// Whether the machine has a QEMU process, and so can have windows.
    #[must_use]
    pub fn is_active(self) -> bool {
        matches!(
            self,
            State::Running | State::Paused | State::ShuttingDown | State::Suspended
        )
    }
}

/// A machine's guest agent, as libvirt sees its channel. The guest opens the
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
    /// From a domain's `<devices>`: libvirt notes in a running machine's
    /// XML whether the guest has its end of each channel open.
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
    /// Paused by libvirt or a person.
    Paused,
    /// Suspended by the guest itself.
    Suspended,
    /// On its way down.
    ShuttingDown,
    /// It crashed, or could not start.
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
            State::ShuttingDown => Self::ShuttingDown,
            State::Off => Self::Off,
            State::Crashed => Self::Failed,
        }
    }

    /// The word for it.
    #[must_use]
    pub fn describe(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Starting => "Starting",
            Self::Running => "Running",
            Self::Paused => "Paused",
            Self::Suspended => "Suspended",
            Self::ShuttingDown => "Shutting down",
            Self::Failed => "Failed",
        }
    }
}

#[cfg(test)]
mod tests;
