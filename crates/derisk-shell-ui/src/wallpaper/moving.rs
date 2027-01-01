//! What a video and a web page have in common: one frame after another.

use std::time::{Duration, Instant};

use derisk_settings_model::Fit;
use mcsapi_canvas::{Canvas, Color32, Filter, Image, Painter, Rect, TextureHandle};

use super::shades::Shades;

/// The frame of a moving wallpaper that is on screen.
#[derive(Default)]
pub(super) struct Frame {
    pub(super) texture: Option<TextureHandle>,
    shades: Option<(Shades, Instant)>,
}

impl Frame {
    /// How often the colours are read: text over a video that changed with
    /// every frame could not be read.
    const EVERY: Duration = Duration::from_secs(2);

    /// Shows `frame`, of `size` and premultiplied.
    pub(super) fn show(&mut self, canvas: &Canvas, size: [usize; 2], frame: Vec<u8>) {
        // Both readers read as many bytes as the size takes.
        let Some(image) = Image::new(size, frame) else {
            return;
        };
        let read = self.shades.as_ref().map(|(_, at)| at.elapsed());
        if read.is_none_or(|ago| ago >= Self::EVERY) {
            self.shades = Some((Shades::of(&image), Instant::now()));
        }
        match &mut self.texture {
            Some(texture) => texture.set(image),
            None => self.texture = Some(canvas.load_texture(image, Filter::Smooth)),
        }
    }

    /// Draws it on each of `screens`, which it fills. Until there is one,
    /// the `fallback` instead of a black flash.
    pub(super) fn draw(
        &self,
        painter: &Painter,
        screens: &[Rect],
        fallback: &dyn Fn(&Painter, Rect),
    ) {
        for &screen in screens {
            let Some(texture) = &self.texture else {
                fallback(painter, screen);
                continue;
            };
            let (rect, uv) = Fit::Fill.place(texture.size(), screen);
            painter.image(texture.id(), rect, uv, Color32::WHITE);
        }
    }

    /// Its size, once there is one.
    pub(super) fn size(&self) -> Option<[usize; 2]> {
        self.texture.as_ref().map(TextureHandle::size)
    }

    /// Its colours, as last read.
    pub(super) fn shades(&self) -> Option<&Shades> {
        self.shades.as_ref().map(|(shades, _)| shades)
    }
}
