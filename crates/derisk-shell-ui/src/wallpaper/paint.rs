//! Painting the wallpaper, whatever it is loaded from.

use std::time::Instant;

use derisk_nearest::Nearest;
use derisk_settings_model::WallpaperKind;
use mcsapi_canvas::{Color32, Mesh, Painter, Pos2, Rect, Theme};

use super::{
    Visibility, WallpaperPainter,
    picture::{draw_picture, load_picture},
    slideshow::interval,
    source::Source,
};
use crate::ui::paint_wallpaper;

impl WallpaperPainter {
    /// Paints the wallpaper on each of `screens`, a monitor each. It is
    /// loaded once, as large as the largest of them needs.
    pub fn paint(&mut self, painter: &Painter, screens: &[Rect], theme: &Theme, seen: Visibility) {
        let ppp = painter.canvas().scale();
        let largest = |side: fn(&Rect) -> f32| screens.iter().map(side).fold(0.0, f32::max);
        let pixels = [largest(Rect::width), largest(Rect::height)]
            .map(|side: f32| (side * ppp).round().nearest());
        if self.loaded_for != Some(pixels) {
            self.loaded_for = Some(pixels);
            self.load(painter, pixels);
            self.logo = Self::load_logo(painter);
        }
        let c = self.config.clone();
        let (logo, with_logo) = (self.logo.as_ref(), self.with_logo);
        let buttons = self.clear_of;
        let fallback = |painter: &Painter, screen: Rect| match c.kind {
            WallpaperKind::Color => {
                painter.rect_filled(screen, 0, c.color.color());
            }
            WallpaperKind::Gradient => gradient(painter, screen, c.color.color(), c.color2.color()),
            _ => {
                let under = buttons.filter(|rect| screen.contains(rect.center()));
                let floor = under.map_or(screen.max.y, |rect| rect.min.y);
                paint_wallpaper(painter, screen, theme);
                if with_logo {
                    let corner = Pos2::new(screen.max.x, floor);
                    Self::paint_logo(painter, corner, theme, logo);
                }
            }
        };
        let error = match &mut self.source {
            Source::Plain | Source::Failed => {
                for screen in screens {
                    fallback(painter, *screen);
                }
                None
            }
            Source::Picture(picture) => {
                let error = picture.poll(painter, c.fit);
                draw_picture(painter, screens, picture, &c, seen.reduce_motion, &fallback);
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
                draw_picture(painter, screens, picture, &c, seen.reduce_motion, &fallback);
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
                page.frame.draw(painter, screens, &fallback);
                error
            }
            Source::Video(video) => {
                let paused = (seen.covered && c.pause_when_covered)
                    || (seen.low_power && c.pause_in_low_power);
                let error = video.advance(painter, paused);
                video.frame.draw(painter, screens, &fallback);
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
