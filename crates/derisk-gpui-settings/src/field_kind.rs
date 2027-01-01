//! What kind of typing a [`Field`] takes: kept, scratch or hidden.

use super::field::Field;

impl Field {
    /// Whether it finds a keyboard layout, of which a browser has none.
    const fn is_layout(self) -> bool {
        #[cfg(not(target_family = "wasm"))]
        {
            matches!(self, Self::NewLayout)
        }
        #[cfg(target_family = "wasm")]
        {
            let _ = self;
            false
        }
    }

    /// Whether this is the Wi-Fi passphrase, which a browser never asks for.
    const fn is_passphrase(self) -> bool {
        #[cfg(not(target_family = "wasm"))]
        {
            matches!(self, Self::Passphrase)
        }
        #[cfg(target_family = "wasm")]
        {
            let _ = self;
            false
        }
    }

    /// Whether these are words for Wallhaven, which a browser cannot ask.
    const fn is_wallhaven(self) -> bool {
        #[cfg(not(target_family = "wasm"))]
        {
            matches!(self, Self::Wallhaven)
        }
        #[cfg(target_family = "wasm")]
        {
            let _ = self;
            false
        }
    }

    /// Whether the text is only typed, never a setting.
    pub(super) const fn scratch(self) -> bool {
        self.is_passphrase()
            || self.is_wallhaven()
            || self.is_layout()
            || matches!(
                self,
                Self::NewApp
                    | Self::NewFolder
                    | Self::NewCalendar
                    | Self::Filter
                    | Self::Current
                    | Self::New
                    | Self::Again
                    | Self::KeyPassword
                    | Self::KeyPin
                    | Self::Code
                    | Self::Rename
                    | Self::BoxName
                    | Self::PrinterAddress
                    | Self::CloudName
                    | Self::CloudPassword
                    | Self::NewReal
                    | Self::NewUser
                    | Self::NewPass
                    | Self::NewAgain
            )
    }

    /// Whether the typing is hidden.
    pub(super) const fn masked(self) -> bool {
        self.is_passphrase()
            || matches!(
                self,
                Self::Current
                    | Self::New
                    | Self::Again
                    | Self::KeyPassword
                    | Self::KeyPin
                    | Self::NewPass
                    | Self::NewAgain
                    | Self::CloudPassword
            )
    }
}
