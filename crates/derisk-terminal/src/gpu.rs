//! The GPU renderer: the frame as plain numbers for `derisk-terminal-gl`,
//! which draws them in one instanced call.
//!
//! Every quad of the frame, rectangles first and glyphs after, becomes one
//! instance. The atlas lives in memory ([`Atlas`]) and only the rows that
//! changed are uploaded, so a frame of text already seen uploads nothing but
//! the quads.

use std::rc::Rc;

use alacritty_terminal::vte::ansi::Rgb;
use derisk_nearest::Nearest;
pub use derisk_terminal_gl::{Error, Failure};
use derisk_terminal_gl::{Instance, Picture};
use winit::{
    event_loop::ActiveEventLoop,
    window::{Window, WindowAttributes},
};

use crate::{
    atlas::Atlas,
    frame::{Frame, Quad},
};

pub struct Renderer {
    gl: derisk_terminal_gl::Renderer,
    /// Instance data, kept between frames so its allocation is.
    instances: Vec<Instance>,
}

impl Renderer {
    /// A window and a renderer for it, on a software GL only if `software_ok`.
    ///
    /// # Errors
    ///
    /// When no GPU can draw it; the window comes along if it was made.
    pub fn new(
        event_loop: &ActiveEventLoop,
        attributes: WindowAttributes,
        software_ok: bool,
    ) -> Result<(Rc<Window>, Self), Failure> {
        let (window, gl) = derisk_terminal_gl::Renderer::new(event_loop, attributes, software_ok)?;
        let instances = Vec::new();
        Ok((window, Self { gl, instances }))
    }

    /// `GL_RENDERER`, for the log.
    #[must_use]
    pub fn name(&self) -> &str {
        self.gl.name()
    }

    /// Follows a window resize.
    pub fn resize(&self) {
        self.gl.resize();
    }

    pub fn draw(&mut self, frame: &Frame, atlas: &mut Atlas) {
        self.instances.clear();
        self.instances
            .extend(frame.rects.iter().chain(&frame.glyphs).map(Quad::instance));
        let changed = atlas.take_dirty().map(|(start, end)| start..end);
        let picture = Picture {
            width: frame.width,
            height: frame.height,
            clear: channels(frame.clear),
            instances: &self.instances,
            atlas: derisk_terminal_gl::Atlas {
                width: atlas.width(),
                height: atlas.height(),
                pixels: atlas.pixels(),
                changed,
            },
        };
        if let Err(error) = self.gl.draw(&picture) {
            tracing::warn!("{error}");
        }
    }
}

/// Red, green and blue from 0 to 1.
fn channels(color: Rgb) -> [f32; 3] {
    [color.r, color.g, color.b].map(|v| f32::from(v) / 255.0)
}

impl Quad {
    /// Its rectangle, its rectangle in the atlas, its colour, and 1 when it
    /// is solid.
    fn instance(&self) -> Instance {
        let (left, top, solid) = match self.atlas {
            Some((left, top)) => (left.nearest(), top.nearest(), 0.0),
            None => (0.0, 0.0, 1.0),
        };
        let (width, height) = (self.width.nearest(), self.height.nearest());
        let [red, green, blue] = channels(self.color);
        [
            self.x.nearest(),
            self.y.nearest(),
            width,
            height,
            left,
            top,
            width,
            height,
            red,
            green,
            blue,
            solid,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quads_become_instances() {
        let glyph = Quad {
            x: -2,
            y: 3,
            width: 8,
            height: 16,
            atlas: Some((40, 50)),
            color: Rgb {
                r: 255,
                g: 0,
                b: 51,
            },
        };
        let expected = [
            -2.0, 3.0, 8.0, 16.0, 40.0, 50.0, 8.0, 16.0, 1.0, 0.0, 0.2, 0.0,
        ];
        assert_eq!(
            glyph.instance().map(f32::to_bits),
            expected.map(f32::to_bits)
        );
        let solid = Quad {
            atlas: None,
            ..glyph
        };
        assert_eq!(solid.instance()[4..6].iter().sum::<f32>().to_bits(), 0);
        assert_eq!(solid.instance()[11].to_bits(), 1.0_f32.to_bits());
    }
}
