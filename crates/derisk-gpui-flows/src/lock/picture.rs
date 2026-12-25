//! The lock screen's own picture, behind everything else on it.

use derisk_settings_model::Settings;
use gpui::{
    AnyElement, IntoElement, ObjectFit, ParentElement, Styled, StyledImage, div, img, rgba,
};

use super::LockView;

impl LockView {
    /// Black at 110 of 255, over the picture.
    const SHADE: u32 = 0x6e;

    /// The picture Settings names for the lock screen, filling the screen;
    /// `None` when there is none and the default wallpaper shows. A picture
    /// can be any brightness, so it is darkened for the clock and the field
    /// to read the same over it.
    pub(super) fn picture() -> Option<AnyElement> {
        let path = derisk_settings_model::default_path()?;
        let (settings, _) = Settings::load(&path).ok()?;
        let picture = settings.wallpaper.lock_screen;
        if picture.as_os_str().is_empty() {
            return None;
        }
        let layer = || div().absolute().top_0().left_0().size_full();
        Some(
            layer()
                .child(img(picture).size_full().object_fit(ObjectFit::Cover))
                .child(layer().bg(rgba(Self::SHADE)))
                .into_any_element(),
        )
    }
}
