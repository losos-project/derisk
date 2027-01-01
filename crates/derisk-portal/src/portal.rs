//! The portal interfaces derisk serves, on ashpd's backend traits.

mod background;
mod file_chooser;
mod screenshot;
mod settings;
mod wallpaper;

use ashpd::{MaybeAppID, PortalError};
use derisk_words::t;

pub use background::Background;
pub use file_chooser::FileChooser;
pub use screenshot::Screenshots;
pub use settings::{Settings, Shared, watch_theme};
pub use wallpaper::Wallpaper;

/// The object path every portal interface lives at.
pub const PATH: &str = "/org/freedesktop/portal/desktop";

fn failed(error: impl std::fmt::Display) -> PortalError {
    PortalError::Failed(error.to_string())
}

fn app_name(app_id: Option<&MaybeAppID>) -> String {
    app_id
        .map(ToString::to_string)
        .filter(|id| !id.is_empty())
        .unwrap_or_else(|| t!("An app").to_owned())
}
