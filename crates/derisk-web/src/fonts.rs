//! The letters the page draws with.

use std::borrow::Cow;

use gpui::App;

/// The fonts the page carries, because GPUI's web platform reads no fonts
/// off the machine.
pub struct Fonts;

impl Fonts {
    /// Hands the fonts to GPUI: Inter, the desktop's own, and Hack for code.
    pub fn install(cx: &App) {
        let fonts = vec![
            Cow::Borrowed(include_bytes!("../fonts/Inter-Regular.ttf").as_slice()),
            Cow::Borrowed(include_bytes!("../fonts/Hack-Regular.ttf").as_slice()),
        ];
        if let Err(error) = cx.text_system().add_fonts(fonts) {
            log::error!("loading the page's fonts: {error}");
        }
    }
}
