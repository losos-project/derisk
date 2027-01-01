//! The system's logo on derisk's gradient.

use derisk_branding::Branding;
use derisk_nearest::Nearest;
use mcsapi_canvas::{Filter, Image, Painter, TextureHandle};

use super::WallpaperPainter;

impl WallpaperPainter {
    /// How wide and high the logo may be.
    pub(crate) fn logo_side() -> f32 {
        56.0
    }

    /// The logo at the size this screen shows it; `None` where the system has
    /// none that can be read.
    pub(super) fn load_logo(painter: &Painter) -> Option<TextureHandle> {
        let side: u32 = (Self::logo_side() * painter.canvas().scale())
            .ceil()
            .nearest();
        let file = Branding::system().logo(side)?;
        let Some(logo) = derisk_icons::load(&file, side) else {
            tracing::warn!("the logo {} is no picture", file.display());
            return None;
        };
        let pixels = [logo.width(), logo.height()].map(Nearest::nearest);
        let logo = Image::from_unmultiplied(pixels, logo.into_raw())?;
        Some(painter.canvas().load_texture(logo, Filter::Smooth))
    }
}
