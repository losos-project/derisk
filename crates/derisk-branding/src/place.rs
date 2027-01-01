//! Where a system keeps its os-release.

/// A place os-release may be in.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Place {
    /// The computer's, as a Flatpak sees it.
    Host,
    /// The system's own; in a Flatpak, that of its runtime.
    System,
    /// What the distribution ships.
    Vendor,
}

impl Place {
    /// Every place, the one to read first at the front.
    pub(crate) fn in_order() -> impl Iterator<Item = Self> {
        [Self::Host, Self::System, Self::Vendor].into_iter()
    }

    /// The file there.
    pub(crate) fn path(self) -> &'static str {
        match self {
            Self::Host => "/run/host/os-release",
            Self::System => "/etc/os-release",
            Self::Vendor => "/usr/lib/os-release",
        }
    }
}
