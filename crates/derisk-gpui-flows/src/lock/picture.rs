//! What is behind everything else on the lock screen.

use derisk_gpui_kit::login::Wallpaper;
use derisk_settings_model::Settings;
use gpui::{
    AnyElement, IntoElement, ObjectFit, ParentElement, Styled, StyledImage, div, img, rgba,
};

use super::LockView;

impl LockView {
    /// Black at 110 of 255, over the picture.
    const SHADE: u32 = 0x6e;

    /// The default wallpaper, with the logo only while the person has picked
    /// no other, and the picture Settings names for the lock screen over it.
    pub(super) fn wallpaper() -> (Wallpaper, Option<AnyElement>) {
        let settings = derisk_settings_model::default_path()
            .and_then(|path| Settings::load(&path).ok())
            .map_or_default(|(settings, _)| settings.wallpaper);
        let wallpaper = if settings.has_logo_locked() {
            Wallpaper::Logo
        } else {
            Wallpaper::Plain
        };
        let picture = settings.lock_screen;
        let picture = (!picture.as_os_str().is_empty()).then(|| Self::shaded(picture));
        (wallpaper, picture)
    }

    /// `picture` filling the screen. It can be any brightness, so it is
    /// darkened for the clock and the field to read the same over it.
    fn shaded(picture: std::path::PathBuf) -> AnyElement {
        let layer = || div().absolute().top_0().left_0().size_full();
        layer()
            .child(img(picture).size_full().object_fit(ObjectFit::Cover))
            .child(layer().bg(rgba(Self::SHADE)))
            .into_any_element()
    }
}
