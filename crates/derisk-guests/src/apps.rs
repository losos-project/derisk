//! One app of a system.

use std::path::PathBuf;

/// One of a system's apps.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuestApp {
    /// What opens it: Android's package (`com.android.chrome`), or the
    /// app's ID in Windows or macOS.
    pub id: String,
    /// Its name in its own system.
    pub name: String,
    /// Whether the system came with it, where that is known.
    pub system: bool,
    /// Its icon, a file that may not be there.
    pub icon: PathBuf,
}
