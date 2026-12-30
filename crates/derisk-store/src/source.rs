//! The stores those systems' apps come from.

use crate::Platform;

/// A store other than Flathub, as `losos-catalogues` knows it.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Source {
    /// F-Droid.
    FDroid,
    /// `IzzyOnDroid`.
    Izzy,
    /// `AppGallery`.
    AppGallery,
    /// Google Play.
    Play,
    /// winget.
    Winget,
    /// Homebrew.
    Homebrew,
    /// The Mac App Store.
    MacStore,
    /// The App Store of the iPhone.
    IphoneStore,
    /// The App Store of the iPad.
    IpadStore,
    /// The App Store of the Apple Watch.
    WatchStore,
    /// The App Store of the Apple TV.
    TvStore,
}

/// What the store can do with an app from a [`Source`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Way {
    /// Install it.
    Install,
    /// Open its page in the store its system has, where the person gets it.
    Page,
    /// Show it, as nothing here runs it yet.
    Show,
}

impl Source {
    /// Every one, each system's in the order an app is taken from them.
    pub const ALL: [Self; 11] = [
        Self::FDroid,
        Self::Izzy,
        Self::AppGallery,
        Self::Play,
        Self::Winget,
        Self::Homebrew,
        Self::MacStore,
        Self::IphoneStore,
        Self::IpadStore,
        Self::WatchStore,
        Self::TvStore,
    ];

    /// The name `losos-catalogues` has for it.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::FDroid => "fdroid",
            Self::Izzy => "izzy",
            Self::AppGallery => "appgallery",
            Self::Play => "play",
            Self::Winget => "winget",
            Self::Homebrew => "homebrew",
            Self::MacStore => "mac-app-store",
            Self::IphoneStore => "iphone-app-store",
            Self::IpadStore => "ipad-app-store",
            Self::WatchStore => "watch-app-store",
            Self::TvStore => "tv-app-store",
        }
    }

    /// The one `losos-catalogues` calls `key`.
    #[must_use]
    pub fn named(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|source| source.key() == key)
    }

    /// The name shown for it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::FDroid => "F-Droid",
            Self::Izzy => "IzzyOnDroid",
            Self::AppGallery => "AppGallery",
            Self::Play => "Google Play",
            Self::Winget => "winget",
            Self::Homebrew => "Homebrew",
            Self::MacStore => "Mac App Store",
            Self::IphoneStore => "iPhone App Store",
            Self::IpadStore => "iPad App Store",
            Self::WatchStore => "Apple Watch App Store",
            Self::TvStore => "Apple TV App Store",
        }
    }

    /// The system its apps are for.
    #[must_use]
    pub const fn platform(self) -> Platform {
        match self {
            Self::FDroid | Self::Izzy | Self::AppGallery | Self::Play => Platform::Android,
            Self::Winget => Platform::Windows,
            Self::Homebrew | Self::MacStore => Platform::MacOs,
            Self::IphoneStore => Platform::Iphone,
            Self::IpadStore => Platform::Ipad,
            Self::WatchStore => Platform::Watch,
            Self::TvStore => Platform::Tv,
        }
    }

    /// Whether this computer has the list of all its apps. The others are
    /// asked for one search at a time.
    #[must_use]
    pub const fn is_listed(self) -> bool {
        matches!(
            self,
            Self::FDroid | Self::Izzy | Self::Winget | Self::Homebrew
        )
    }

    /// Whether it says more of an app when asked about that one.
    #[must_use]
    pub const fn has_more(self) -> bool {
        matches!(self, Self::AppGallery | Self::Play | Self::Winget)
    }

    /// What can be done with its apps.
    #[must_use]
    pub const fn way(self) -> Way {
        match self {
            Self::MacStore | Self::IphoneStore | Self::IpadStore => Way::Page,
            Self::WatchStore | Self::TvStore => Way::Show,
            _ => Way::Install,
        }
    }
}
