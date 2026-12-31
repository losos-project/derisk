//! What a video and a web page have in common: one frame after another.

use std::time::{Duration, Instant};

use mcsapi_canvas::{Canvas, Filter, Image, TextureHandle};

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

    /// Its colours, as last read.
    pub(super) fn shades(&self) -> Option<&Shades> {
        self.shades.as_ref().map(|(shades, _)| shades)
    }
}
