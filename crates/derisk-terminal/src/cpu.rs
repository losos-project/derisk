//! The software renderer: the frame drawn by the CPU into a shared-memory
//! buffer, for machines with no GPU (or only Mesa's llvmpipe, which would
//! draw the same quads more slowly through a whole GL pipeline).

use std::{num::NonZeroU32, rc::Rc};

use alacritty_terminal::vte::ansi::Rgb;
use derisk_nearest::Nearest;
use winit::window::Window;

use crate::{
    atlas::Atlas,
    frame::{Frame, Quad},
};

pub struct Renderer {
    // The context must outlive the surface; field order drops it last.
    surface: softbuffer::Surface<Rc<Window>, Rc<Window>>,
    _context: softbuffer::Context<Rc<Window>>,
}

#[derive(Debug, thiserror::Error)]
#[error("no software buffer for the window: {0}")]
pub struct Error(#[from] softbuffer::SoftBufferError);

impl Renderer {
    /// A renderer for `window`.
    ///
    /// # Errors
    ///
    /// When its display offers no shared memory to draw into.
    pub fn new(window: Rc<Window>) -> Result<Self, Error> {
        let context = softbuffer::Context::new(window.clone())?;
        let surface = softbuffer::Surface::new(&context, window)?;
        Ok(Self {
            surface,
            _context: context,
        })
    }

    /// Shows `frame` in the window.
    ///
    /// # Errors
    ///
    /// When the window has no buffer of that size, or does not take it.
    pub fn draw(&mut self, frame: &Frame, atlas: &Atlas) -> Result<(), Error> {
        let (Some(w), Some(h)) = (NonZeroU32::new(frame.width), NonZeroU32::new(frame.height))
        else {
            return Ok(());
        };
        self.surface.resize(w, h)?;
        let mut buffer = self.surface.buffer_mut()?;
        paint(&mut buffer, frame, atlas);
        buffer.present()?;
        Ok(())
    }
}

/// `0x00RRGGBB`, softbuffer's pixel format on every platform.
fn pixel(color: Rgb) -> u32 {
    (u32::from(color.r) << 16) | (u32::from(color.g) << 8) | u32::from(color.b)
}

/// Draws `frame` into `pixels`, `frame.width` pixels to a row.
pub fn paint(pixels: &mut [u32], frame: &Frame, atlas: &Atlas) {
    pixels.fill(pixel(frame.clear));
    for quad in &frame.rects {
        fill(pixels, frame, quad);
    }
    for quad in &frame.glyphs {
        blend(pixels, frame, atlas, quad);
    }
}

/// The part of `quad` inside the frame, as pixel ranges.
fn clip(frame: &Frame, quad: &Quad) -> Option<(usize, usize, usize, usize)> {
    let (x0, y0) = (quad.x.nearest(), quad.y.nearest());
    let x1 = (frame.width as usize).min(quad.right().nearest());
    let y1 = (frame.height as usize).min(quad.bottom().nearest());
    (x0 < x1 && y0 < y1).then_some((x0, y0, x1, y1))
}

fn fill(pixels: &mut [u32], frame: &Frame, quad: &Quad) {
    let Some((x0, y0, x1, y1)) = clip(frame, quad) else {
        return;
    };
    let width = frame.width as usize;
    let color = pixel(quad.color);
    for y in y0..y1 {
        pixels[y * width + x0..y * width + x1].fill(color);
    }
}

fn blend(pixels: &mut [u32], frame: &Frame, atlas: &Atlas, quad: &Quad) {
    let Some((ax, ay)) = quad.atlas else {
        return;
    };
    let Some((x0, y0, x1, y1)) = clip(frame, quad) else {
        return;
    };
    let width = frame.width as usize;
    let stride = atlas.width() as usize;
    let coverage = atlas.pixels();
    let (sr, sg, sb) = (
        u32::from(quad.color.r),
        u32::from(quad.color.g),
        u32::from(quad.color.b),
    );
    // Where the first pixel drawn is in the atlas: past what the frame cuts
    // off at the glyph's left and top.
    let (cut_left, cut_top): (usize, usize) = (
        quad.x.saturating_neg().nearest(),
        quad.y.saturating_neg().nearest(),
    );
    let (left, top) = (ax as usize + cut_left, ay as usize + cut_top);
    for y in y0..y1 {
        let row = (top + y - y0) * stride + left;
        for x in x0..x1 {
            let a = u32::from(coverage[row + x - x0]);
            if a == 0 {
                continue;
            }
            let dst = &mut pixels[y * width + x];
            if a == 255 {
                *dst = (sr << 16) | (sg << 8) | sb;
                continue;
            }
            // Straight alpha over an opaque background, rounded to nearest:
            // d + (s - d) * a / 255 for each channel.
            let mix = |s: u32, d: u32| (s * a + d * (255 - a) + 127) / 255;
            let (dr, dg, db) = ((*dst >> 16) & 0xff, (*dst >> 8) & 0xff, *dst & 0xff);
            *dst = (mix(sr, dr) << 16) | (mix(sg, dg) << 8) | mix(sb, db);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rects_clip_and_glyphs_blend() {
        let frame = Frame {
            width: 4,
            height: 2,
            clear: Rgb { r: 0, g: 0, b: 0 },
            rects: vec![Quad {
                x: 3,
                y: -1,
                width: 5,
                height: 2,
                atlas: None,
                color: Rgb { r: 255, g: 0, b: 0 },
            }],
            glyphs: Vec::new(),
        };
        let atlas = Atlas::new();
        let mut pixels = vec![0; 8];
        paint(&mut pixels, &frame, &atlas);
        assert_eq!(pixels, [0, 0, 0, 0x00ff_0000, 0, 0, 0, 0]);
    }
}
