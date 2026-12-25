//! The GPU renderer: the frame as one instanced draw call through OpenGL ES
//! 3 (or desktop OpenGL 3.3 where only that is offered), over EGL.
//!
//! Every quad of the frame, rectangles first and glyphs after, goes into one
//! instance buffer; a vertex shader turns each into a rectangle and a
//! fragment shader either fills it or tints the glyph's coverage from the
//! atlas texture. The atlas lives in memory ([`Atlas`]) and only the rows
//! that changed are uploaded, so a frame of text already seen uploads
//! nothing but the quads.

mod context;
mod shaders;

use std::rc::Rc;

use derisk_nearest::Nearest;
use glow::HasContext;
use glutin::{
    context::PossiblyCurrentContext,
    prelude::GlSurface,
    surface::{Surface, WindowSurface},
};
use glutin_winit::GlWindow;
use winit::window::Window;

use crate::{atlas::Atlas, frame::Frame};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("no OpenGL display: {0}")]
    Display(String),
    #[error("no OpenGL ES 3 or OpenGL 3.3 context: {0}")]
    Context(#[source] Box<glutin::error::Error>),
    #[error("no OpenGL surface for the window: {0}")]
    Surface(String),
    #[error("OpenGL is drawn in software here ({0}), which the software renderer does faster")]
    Software(String),
    #[error("the shaders did not build: {0}")]
    Shader(String),
}

pub struct Renderer {
    gl: glow::Context,
    program: glow::Program,
    vao: glow::VertexArray,
    instances: glow::Buffer,
    texture: glow::Texture,
    viewport: Option<glow::UniformLocation>,
    atlas_size: Option<glow::UniformLocation>,
    /// The atlas size the texture was last allocated at.
    uploaded: Option<(u32, u32)>,
    /// Instance data, kept between frames so its allocation is.
    scratch: Vec<f32>,
    // Drop the surface before the context it was made current with.
    surface: Surface<WindowSurface>,
    context: PossiblyCurrentContext,
    /// `GL_RENDERER`, for the log.
    pub name: String,
}

/// A window that could not be given a GPU renderer, if one was made, and
/// why not.
pub type Failure = (Option<Rc<Window>>, Error);

/// Floats per instance: the rectangle, the atlas rectangle, the colour.
const STRIDE: usize = 12;

impl Renderer {
    /// Follows a window resize.
    pub fn resize(&self, window: &Window) {
        window.resize_surface(&self.surface, &self.context);
    }

    pub fn draw(&mut self, window: &Window, frame: &Frame, atlas: &mut Atlas) {
        self.scratch.clear();
        for quad in frame.rects.iter().chain(&frame.glyphs) {
            let (u, v, solid) = match quad.atlas {
                Some((u, v)) => (u.nearest(), v.nearest(), 0.0),
                None => (0.0, 0.0, 1.0),
            };
            let (width, height) = (quad.width.nearest(), quad.height.nearest());
            let c = |v: u8| f32::from(v) / 255.0;
            self.scratch.extend_from_slice(&[
                quad.x.nearest(),
                quad.y.nearest(),
                width,
                height,
                u,
                v,
                width,
                height,
                c(quad.color.r),
                c(quad.color.g),
                c(quad.color.b),
                solid,
            ]);
        }
        let gl = &self.gl;
        // SAFETY: the context is current: nothing else makes one current on
        // this thread.
        unsafe {
            gl.bind_texture(glow::TEXTURE_2D, Some(self.texture));
            let size = (atlas.width(), atlas.height());
            let dirty = atlas.take_dirty();
            if self.uploaded != Some(size) {
                gl.tex_image_2d(
                    glow::TEXTURE_2D,
                    0,
                    glow::R8.cast_signed(),
                    size.0.nearest(),
                    size.1.nearest(),
                    0,
                    glow::RED,
                    glow::UNSIGNED_BYTE,
                    glow::PixelUnpackData::Slice(Some(atlas.pixels())),
                );
                self.uploaded = Some(size);
            } else if let Some((start, end)) = dirty {
                let rows = &atlas.pixels()[(start * size.0) as usize..(end * size.0) as usize];
                gl.tex_sub_image_2d(
                    glow::TEXTURE_2D,
                    0,
                    0,
                    start.nearest(),
                    size.0.nearest(),
                    (end - start).nearest(),
                    glow::RED,
                    glow::UNSIGNED_BYTE,
                    glow::PixelUnpackData::Slice(Some(rows)),
                );
            }

            gl.viewport(0, 0, frame.width.nearest(), frame.height.nearest());
            let c = |v: u8| f32::from(v) / 255.0;
            gl.clear_color(c(frame.clear.r), c(frame.clear.g), c(frame.clear.b), 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
            gl.use_program(Some(self.program));
            gl.uniform_2_f32(
                self.viewport.as_ref(),
                frame.width.nearest(),
                frame.height.nearest(),
            );
            gl.uniform_2_f32(self.atlas_size.as_ref(), size.0.nearest(), size.1.nearest());
            gl.bind_vertex_array(Some(self.vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.instances));
            let bytes = std::slice::from_raw_parts(
                self.scratch.as_ptr().cast::<u8>(),
                self.scratch.len() * 4,
            );
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, glow::STREAM_DRAW);
            gl.draw_arrays_instanced(
                glow::TRIANGLE_STRIP,
                0,
                4,
                (self.scratch.len() / STRIDE).nearest(),
            );
        }
        window.pre_present_notify();
        if let Err(error) = self.surface.swap_buffers(&self.context) {
            tracing::warn!("swapping buffers: {error}");
        }
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        // SAFETY: still current; these are this renderer's own objects.
        unsafe {
            self.gl.delete_program(self.program);
            self.gl.delete_vertex_array(self.vao);
            self.gl.delete_buffer(self.instances);
            self.gl.delete_texture(self.texture);
        }
    }
}
