//! The screenshot in grey, as ocrs takes it, and the pieces it is searched in.

use derisk_nearest::Nearest;
use ocrs::ImageSource;

use crate::Image;

/// A picture with one byte for each pixel.
pub(super) struct Picture {
    pub(super) width: usize,
    pub(super) height: usize,
    pixels: Vec<u8>,
}

impl Picture {
    /// `image` in grey, weighted as ocrs' models were trained (ITU BT.601).
    pub(super) fn new(image: &Image<'_>) -> Self {
        let pixels = image.rgba.as_chunks::<4>().0.iter();
        let grey = |[r, g, b, _]: &[u8; 4]| {
            let sum = u32::from(*r) * 299 + u32::from(*g) * 587 + u32::from(*b) * 114;
            (sum / 1000).nearest()
        };
        Self {
            width: image.width.nearest(),
            height: image.height.nearest(),
            pixels: pixels.map(grey).collect(),
        }
    }

    /// The picture for ocrs.
    pub(super) fn source(&self) -> Result<ImageSource<'_>, String> {
        ImageSource::from_bytes(&self.pixels, (self.width.nearest(), self.height.nearest()))
            .map_err(|e| e.to_string())
    }

    /// Light where this one is dark.
    pub(super) fn inverted(&self) -> Self {
        Self {
            pixels: self.pixels.iter().map(|p| 255 - p).collect(),
            ..*self
        }
    }

    /// The `width` by `height` pixels at `x` and `y`, or what is left there.
    /// `None` where there is nothing to read: every pixel looks the same.
    pub(super) fn piece(&self, x: usize, y: usize, width: usize, height: usize) -> Option<Self> {
        /// How many of the 256 greys the faintest text differs by.
        const FAINTEST: u8 = 8;

        let width = width.min(self.width - x);
        let rows = self.pixels.chunks_exact(self.width).skip(y).take(height);
        let pixels: Vec<u8> = rows.flat_map(|row| &row[x..x + width]).copied().collect();
        let (least, most) = (pixels.iter().min()?, pixels.iter().max()?);
        (most - least >= FAINTEST).then_some(Self {
            width,
            height: pixels.len() / width,
            pixels,
        })
    }

    /// With dark text on a light ground, which ocrs finds more of: what
    /// most of the picture is, is the ground.
    pub(super) fn on_light(self) -> Self {
        let dark = self.pixels.iter().filter(|p| **p < 128).count();
        if dark * 2 > self.pixels.len() {
            self.inverted()
        } else {
            self
        }
    }
}
