//! The portal interfaces derisk serves, on ashpd's backend traits where those
//! can say all there is to say.

mod access;
mod account;
mod app_chooser;
mod background;
mod dynamic_launcher;
mod file_chooser;
mod print;
mod screenshot;
mod settings;
mod wallpaper;

use ashpd::{
    MaybeAppID, PortalError,
    zbus::{self, Connection},
};

use crate::{apps::Apps, dialogs::Dialogs};

pub use access::Access;
pub use account::Account;
pub use app_chooser::AppChooser;
pub use background::Background;
pub use dynamic_launcher::DynamicLauncher;
pub use file_chooser::FileChooser;
pub use print::Print;
pub use screenshot::Screenshots;
pub use settings::{Settings, Shared, watch_theme};
pub use wallpaper::Wallpaper;

/// The object path every portal interface lives at.
pub const PATH: &str = "/org/freedesktop/portal/desktop";

/// The portals that do nothing but ask the person.
pub struct Questions;

impl Questions {
    /// Serves them on `connection`, asking in `dialogs`.
    ///
    /// # Errors
    /// When the bus is gone, or has such a portal already.
    pub async fn serve(connection: &Connection, dialogs: &Dialogs) -> zbus::Result<()> {
        let server = connection.object_server();
        server.at(PATH, Access::new(dialogs.clone())).await?;
        server.at(PATH, Account::new(dialogs.clone())).await?;
        server.at(PATH, AppChooser::new(dialogs.clone())).await?;
        server
            .at(PATH, DynamicLauncher::new(dialogs.clone()))
            .await?;
        server.at(PATH, Print::new(dialogs.clone())).await?;
        Ok(())
    }
}

fn failed(error: impl std::fmt::Display) -> PortalError {
    PortalError::Failed(error.to_string())
}

fn app_name(app_id: Option<&MaybeAppID>) -> String {
    Apps::name(&app_id.map_or_default(ToString::to_string))
}
