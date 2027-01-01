//! The logo on the login screen's wallpaper.

use std::sync::{Arc, OnceLock};

use derisk_branding::Branding;
use derisk_nearest::Nearest;
use gpui::{
    App, Bounds, Corners, Global, Hsla, Pixels, Point, RenderImage, Window, point, px, size,
};
use image::Frame;

use super::brush::Brush;

/// The system's logo, or derisk's mark where it has none.
#[derive(Default)]
pub(super) struct Logo {
    /// What [`Logo::load`] found at the first painting.
    picture: OnceLock<Option<Arc<RenderImage>>>,
}

impl Global for Logo {}

impl Logo {
    /// How wide and high the logo may be.
    fn side() -> f32 {
        56.0
    }

    /// Paints it in the lower right corner of the screen `bounds`, derisk's
    /// mark in `accent` and `ground`.
    pub(super) fn paint(
        bounds: Bounds<Pixels>,
        [accent, ground]: [Hsla; 2],
        window: &mut Window,
        cx: &mut App,
    ) {
        let center = bounds.bottom_right() - point(px(64.0), px(56.0));
        let scale = window.scale_factor();
        let Some(picture) = cx
            .default_global::<Self>()
            .picture
            .get_or_init(|| Self::load(scale))
        else {
            return Self::mark(center, accent, ground, window);
        };
        let [w, h] = [picture.size(0).width, picture.size(0).height].map(|side| {
            let side: f32 = i32::from(side).nearest();
            side
        });
        let fit = Self::side() / w.max(h);
        let place = Bounds::centered_at(center, size(px(w * fit), px(h * fit)));
        if let Err(error) =
            window.paint_image(place, place, Corners::default(), picture.clone(), 0, false)
        {
            tracing::warn!("painting the logo: {error}");
        }
    }

    /// The system's logo for a screen with `scale` pixels to a point.
    fn load(scale: f32) -> Option<Arc<RenderImage>> {
        let side = (Self::side() * scale).ceil().nearest();
        let file = Branding::system().logo(side)?;
        let mut logo = derisk_icons::load(&file, side)?;
        // GPUI takes blue first.
        for pixel in logo.pixels_mut() {
            pixel.0.swap(0, 2);
        }
        Some(Arc::new(RenderImage::new(vec![Frame::new(logo)])))
    }

    /// derisk's own: a d in a circle.
    fn mark(center: Point<Pixels>, accent: Hsla, ground: Hsla, window: &mut Window) {
        let (mut brush, ink) = (Brush::new(window), ground.opacity(0.9));
        brush.disc(center, 18.0, accent.opacity(0.35));
        // Its bowl, and its stem on the right.
        let bowl = center + point(px(-0.5), px(3.0));
        brush.ring(bowl, 4.0, 1.5, 1.0, ink);
        brush.rounded(center + point(px(4.5), px(0.0)), 1.5, 16.0, 0.0, ink);
    }
}
