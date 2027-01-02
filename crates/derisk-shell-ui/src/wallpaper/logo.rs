//! The system's logo on derisk's gradient.

use derisk_branding::Branding;
use derisk_nearest::Nearest;
use derisk_settings_model::Fit;
use mcsapi_canvas::{
    Color32, Filter, Image, Painter, Pos2, Rect, Stroke, TextureHandle, Theme, Vec2,
};

use super::{WallpaperPainter, placement};

impl WallpaperPainter {
    /// How wide and high the logo may be.
    fn logo_side() -> f32 {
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

    /// Paints the `logo`, or derisk's mark without one, in the lower right
    /// corner `corner`.
    pub(super) fn paint_logo(
        painter: &Painter,
        corner: Pos2,
        theme: &Theme,
        logo: Option<&TextureHandle>,
    ) {
        let mark = corner - Vec2::new(64.0, 56.0);
        if let Some(logo) = logo {
            let room = Rect::from_center_size(mark, Vec2::splat(Self::logo_side()));
            let (place, uv) = placement(Fit::Fit, logo.size(), room);
            painter.image(logo.id(), place, uv, Color32::WHITE);
            return;
        }
        painter.circle_filled(mark, 18.0, theme.accent.gamma_multiply(0.35));
        // The mark's d: its bowl, and its stem on the right.
        let ink = Stroke::new(1.5, theme.background.gamma_multiply(0.9));
        painter.circle_stroke(mark + Vec2::new(-0.5, 3.0), 4.0, ink);
        let stem = mark + Vec2::new(4.5, 0.0);
        let half = Vec2::new(0.0, 8.0);
        painter.line(vec![stem - half, stem + half], ink);
    }
}
