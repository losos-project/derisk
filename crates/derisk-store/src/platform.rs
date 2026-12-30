//! The systems whose apps the store has beside Flathub's.

use crate::Source;

/// A system other than this one, whose apps run in a machine of its own.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Platform {
    /// Android.
    Android,
    /// Windows.
    Windows,
    /// macOS.
    MacOs,
    /// iOS.
    Iphone,
    /// iPadOS.
    Ipad,
    /// watchOS.
    Watch,
    /// tvOS.
    Tv,
}

impl Platform {
    /// Every one, in the order the store lists them.
    pub const ALL: [Self; 7] = [
        Self::Android,
        Self::Windows,
        Self::MacOs,
        Self::Iphone,
        Self::Ipad,
        Self::Watch,
        Self::Tv,
    ];

    /// The name shown for it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Android => "Android",
            Self::Windows => "Windows",
            Self::MacOs => "macOS",
            Self::Iphone => "iPhone",
            Self::Ipad => "iPad",
            Self::Watch => "Apple Watch",
            Self::Tv => "Apple TV",
        }
    }

    /// The derisk app that sets it up, for those that have one.
    #[must_use]
    pub const fn app(self) -> Option<&'static str> {
        match self {
            Self::Android => Some("org.derisk.android"),
            Self::Windows => Some("org.derisk.windows"),
            Self::MacOs => Some("org.derisk.macos"),
            Self::Iphone | Self::Ipad | Self::Watch | Self::Tv => None,
        }
    }

    /// Its stores, in the order an app that several have is taken from.
    pub fn sources(self) -> impl Iterator<Item = Source> {
        Source::ALL
            .into_iter()
            .filter(move |source| source.platform() == self)
    }

    /// Whether one of its stores has a list of all its apps. The others
    /// only answer searches.
    #[must_use]
    pub fn is_listed(self) -> bool {
        self.sources().any(Source::is_listed)
    }
}
