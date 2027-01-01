//! The picture an app sends along.

use std::sync::Arc;

use derisk_decode::Decoder;
use gpui::{ImageSource, RenderImage};
use image::Frame;

/// A picture that GPUI can draw.
pub(super) struct Picture(Arc<RenderImage>);

impl Picture {
    /// The picture in `file`, unless there is none or it is damaged. It is
    /// another program's, so a process that can do nothing else decodes it.
    pub(super) fn read(file: &[u8]) -> Option<Self> {
        if file.is_empty() {
            return None;
        }
        let decoded = Decoder::decode(file)
            .inspect_err(|error| tracing::warn!("the app's picture: {error}"))
            .ok()?;
        let mut pixels = decoded.into_rgba8();
        // GPUI wants blue first.
        for pixel in pixels.pixels_mut() {
            pixel.0.swap(0, 2);
        }
        Some(Self(Arc::new(RenderImage::new(vec![Frame::new(pixels)]))))
    }

    pub(super) fn source(&self) -> ImageSource {
        Arc::clone(&self.0).into()
    }
}
