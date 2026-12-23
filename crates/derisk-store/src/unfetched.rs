//! Why Flathub's catalogue could not be fetched, as the store tells it.

/// A failed `flatpak update --appstream`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Unfetched {
    /// Flathub did not answer.
    Unreachable,
    /// Anything else, in flatpak's words.
    Failed(String),
}

impl From<String> for Unfetched {
    /// flatpak goes on without the remote's summary when it cannot fetch it,
    /// then finds neither catalogue in the summary it lacks. So without a
    /// network it says `No such ref 'appstream2/x86_64' in remote flathub`,
    /// after this prefix, which it does not translate.
    fn from(error: String) -> Self {
        if error.starts_with("Error updating appstream2: ") {
            Self::Unreachable
        } else {
            Self::Failed(error)
        }
    }
}

impl Unfetched {
    /// What to tell the person, with the machine flatpak runs in.
    pub fn told(self, machine: Option<&str>) -> String {
        match (self, machine) {
            (Self::Failed(error), _) => error,
            (Self::Unreachable, Some(machine)) => format!(
                "The {machine} machine could not reach Flathub. \
                 Check that this computer is online, then try again."
            ),
            (Self::Unreachable, None) => "Flathub could not be reached. \
                 Check that this computer is online, then try again."
                .to_owned(),
        }
    }
}
