//! Setting the wallpaper, through derisk's settings file.

use ashpd::{
    MaybeAppID, PortalError, Uri, WindowIdentifierType,
    async_trait::async_trait,
    backend::{Result, request::RequestImpl, wallpaper::WallpaperImpl},
    desktop::{
        HandleToken,
        wallpaper::{SetOn, WallpaperOptions},
    },
};
use derisk_dialogs::Question;
use derisk_words::t;

use super::{app_name, failed};
use crate::{dialogs::Dialogs, files};

/// `org.freedesktop.impl.portal.Wallpaper`: a picture as the desktop
/// background, through derisk's own settings file.
pub struct Wallpaper {
    dialogs: Dialogs,
}

impl Wallpaper {
    /// The portal, which asks in `dialogs`.
    #[must_use]
    pub const fn new(dialogs: Dialogs) -> Self {
        Self { dialogs }
    }
}

#[async_trait]
impl RequestImpl for Wallpaper {
    async fn close(&self, token: HandleToken) {
        self.dialogs.close(&token.to_string());
    }
}

#[async_trait]
impl WallpaperImpl for Wallpaper {
    async fn with_uri(
        &self,
        token: HandleToken,
        app_id: Option<MaybeAppID>,
        window_identifier: Option<WindowIdentifierType>,
        uri: Uri,
        options: WallpaperOptions,
    ) -> Result<()> {
        let set_on = options.set_on().unwrap_or(SetOn::Background);
        let (desktop, lock) = (set_on != SetOn::Lockscreen, set_on != SetOn::Background);
        let picture = files::path_from_uri(uri.as_str())
            .ok_or_else(|| PortalError::InvalidArgument(format!("not a local file: {uri}")))?;
        // Without a preview the frontend has already asked; with one, the
        // backend is meant to show the picture first, so ask here.
        if options.show_preview() == Some(true) {
            let app = app_name(app_id.as_ref());
            let parent = window_identifier.map_or_default(|w| w.to_string());
            let id = app_id.as_ref().map_or_default(ToString::to_string);
            let name = picture
                .file_name()
                .map_or_default(|n| n.to_string_lossy().into_owned());
            let wants = match set_on {
                SetOn::Background => t!(
                    "%{app} wants to set %{name} as the desktop background.",
                    app,
                    name
                ),
                SetOn::Lockscreen => t!(
                    "%{app} wants to set %{name} as the lock screen's picture.",
                    app,
                    name
                ),
                SetOn::Both => t!(
                    "%{app} wants to set %{name} as the desktop background and the lock screen's picture.",
                    app,
                    name
                ),
            };
            let question = Question::new(t!("Change the background?"))
                .from_app(id, parent)
                .because(
                    wants,
                    t!("You can change it back in Settings, under Wallpaper."),
                )
                .buttons(t!("Set Background"), t!("Cancel"))
                .icon("preferences-desktop-wallpaper-symbolic");
            let token = token.to_string();
            let granted = self.dialogs.grants(&token, &question).await;
            if !granted.map_err(failed)? {
                return Err(PortalError::Cancelled("the wallpaper was declined".into()));
            }
        }
        let data = files::data_home().ok_or_else(|| failed("HOME is not set"))?;
        // Each gets its own folder: installing one removes the previous
        // copy in its folder, which must not be the other's picture.
        let install = |folder: &str| {
            files::install_wallpaper(&picture, &data.join("derisk").join(folder))
                .map_err(|e| PortalError::InvalidArgument(e.to_string()))
        };
        let path =
            derisk_settings_model::default_path().ok_or_else(|| failed("HOME is not set"))?;
        let (mut settings, _warnings) =
            derisk_settings_model::Settings::load(&path).map_err(failed)?;
        if desktop {
            settings.wallpaper.kind = derisk_settings_model::WallpaperKind::Image;
            settings.wallpaper.path = install("wallpapers")?;
        }
        if lock {
            settings.wallpaper.lock_screen = install("lock-screen")?;
        }
        // The session polls the file and repaints within a second.
        settings.save(&path).map_err(failed)
    }
}
