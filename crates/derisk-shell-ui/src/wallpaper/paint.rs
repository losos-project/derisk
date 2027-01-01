//! Painting the wallpaper, whatever it is loaded from.

use std::time::Instant;

use derisk_nearest::Nearest;
use derisk_settings_model::WallpaperKind;
use mcsapi_canvas::{Color32, Mesh, Painter, Rect, Theme};

use super::{
    Visibility, WallpaperPainter,
    picture::{draw_picture, load_picture},
    slideshow::interval,
    source::Source,
};
use crate::ui::paint_wallpaper;

impl WallpaperPainter {
    /// Paints the wallpaper over `screen`.
    pub fn paint(&mut self, painter: &Painter, screen: Rect, theme: &Theme, seen: Visibility) {
        let ppp = painter.canvas().scale();
        let pixels = [screen.width(), screen.height()].map(|side| (side * ppp).round().nearest());
        if self.loaded_for != Some(pixels) {
            self.loaded_for = Some(pixels);
            self.load(painter, pixels);
            self.logo = Self::load_logo(painter);
        }
        let c = self.config.clone();
        let logo = self.logo.as_ref();
        let fallback = |painter: &Painter| match c.kind {
            WallpaperKind::Color => {
                painter.rect_filled(screen, 0, c.color.color());
            }
            WallpaperKind::Gradient => gradient(painter, screen, c.color.color(), c.color2.color()),
            _ => paint_wallpaper(painter, screen, theme, logo),
        };
        let error = match &mut self.source {
            Source::Plain | Source::Failed => {
                fallback(painter);
                None
            }
            Source::Picture(picture) => {
                let error = picture.poll(painter, c.fit);
                draw_picture(painter, screen, picture, &c, seen.reduce_motion, &fallback);
                error
            }
            Source::Slideshow {
                files,
                order,
                index,
                next_change,
                picture,
            } => {
                if Instant::now() >= *next_change && picture.pending.is_none() {
                    *index = (*index + 1) % files.len();
                    *next_change = Instant::now() + interval(&c);
                    let next = files[order[*index]].clone();
                    picture.pending = Some(load_picture(next, c.fit, pixels));
                }
                // A picture that fails to decode is skipped, not fatal.
                let error = picture.poll(painter, c.fit);
                draw_picture(painter, screen, picture, &c, seen.reduce_motion, &fallback);
                painter
                    .canvas()
                    .request_repaint_after(next_change.saturating_duration_since(Instant::now()));
                if let Some(e) = error {
                    tracing::warn!("wallpaper: {e}");
                }
                None
            }
            Source::Web(page) => {
                let hidden = (seen.covered && c.pause_when_covered)
                    || (seen.low_power && c.pause_in_low_power);
                let error = page.advance(painter, hidden);
                match &page.frame.texture {
                    // The page was laid out for this screen; a frame of a
                    // lowered scale stretches over it.
                    Some(texture) => {
                        let full = Rect::WHOLE;
                        painter.image(texture.id(), screen, full, Color32::WHITE);
                    }
                    // Loading: the default instead of a black flash.
                    None => fallback(painter),
                }
                error
            }
            Source::Video(video) => {
                let paused = (seen.covered && c.pause_when_covered)
                    || (seen.low_power && c.pause_in_low_power);
                let error = video.advance(painter, paused);
                match &video.frame.texture {
                    Some(texture) => {
                        let full = Rect::WHOLE;
                        painter.image(texture.id(), screen, full, Color32::WHITE);
                    }
                    None => fallback(painter),
                }
                error
            }
        };
        if let Some(e) = error {
            self.fail(&e);
        }
    }
}

/// A top-to-bottom gradient.
fn gradient(painter: &Painter, screen: Rect, top: Color32, bottom: Color32) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(screen.min, top);
    mesh.colored_vertex(screen.right_top(), top);
    mesh.colored_vertex(screen.left_bottom(), bottom);
    mesh.colored_vertex(screen.max, bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 2, 3);
    painter.mesh(mesh);
}
