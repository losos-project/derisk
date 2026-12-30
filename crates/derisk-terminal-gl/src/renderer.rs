//! The renderer: a picture as one instanced draw call.
//!
//! Every rectangle goes into one instance buffer. A vertex shader turns each
//! into a triangle strip, and a fragment shader either fills it or tints the
//! glyph's coverage from the atlas texture. Only the atlas rows that changed
//! are uploaded, so a picture of glyphs already seen uploads nothing but the
//! rectangles.

mod setup;
mod upload;

use std::rc::Rc;

use derisk_nearest::Nearest;
use glow::HasContext;
use winit::{
    event_loop::ActiveEventLoop,
    window::{Window, WindowAttributes},
};

use crate::{DrawError, Failure, Picture, target::Target};

/// A window's OpenGL context and what this crate keeps on the GPU.
pub struct Renderer {
    gl: glow::Context,
    program: glow::Program,
    vao: glow::VertexArray,
    instances: glow::Buffer,
    texture: glow::Texture,
    viewport: Option<glow::UniformLocation>,
    atlas_size: Option<glow::UniformLocation>,
    /// The size of the atlas on the GPU, `None` when that is out of date.
    uploaded: Option<(u32, u32)>,
    name: String,
    // Dropped last: it holds the context the objects above are in.
    target: Target,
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
        let target = Target::open(event_loop, attributes)?;
        let window = target.window().clone();
        match Self::with_target(target, software_ok) {
            Ok(renderer) => Ok((window, renderer)),
            Err(error) => Err((Some(window), error)),
        }
    }

    /// `GL_RENDERER`, the driver's name for what draws.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Follows a window resize.
    pub fn resize(&self) {
        self.target.resize();
    }

    /// Draws `picture` and shows it in the window.
    ///
    /// # Errors
    ///
    /// When a length in `picture` is wrong, or OpenGL cannot draw or show it.
    /// The window then keeps what it showed.
    pub fn draw(&mut self, picture: &Picture<'_>) -> Result<(), DrawError> {
        let atlas = &picture.atlas;
        // Forgotten until this one is there, so that an error sends it whole.
        let uploaded = self.uploaded.take();
        let changed = atlas.changed_bytes()?;
        self.target.current()?;
        let size = (atlas.width, atlas.height);
        // SAFETY: the context is current until this returns, `changed` is
        // from this atlas, and `paint` draws the instances just uploaded.
        unsafe {
            self.upload_atlas(atlas, changed, uploaded == Some(size));
            self.upload_instances(picture.instances)?;
            self.uploaded = Some(size);
            self.paint(picture);
        }
        self.target.show()
    }

    /// Clears the window and draws every instance in the buffer.
    ///
    /// # Safety
    ///
    /// The context must be current, and the instance buffer must hold
    /// `picture`'s.
    unsafe fn paint(&self, picture: &Picture<'_>) {
        let gl = &self.gl;
        let atlas = &picture.atlas;
        let [red, green, blue] = picture.clear;
        // SAFETY: the context is current, and the buffer has as many
        // instances as are drawn.
        unsafe {
            gl.viewport(0, 0, picture.width.nearest(), picture.height.nearest());
            gl.clear_color(red, green, blue, 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
            gl.use_program(Some(self.program));
            gl.uniform_2_f32(
                self.viewport.as_ref(),
                picture.width.nearest(),
                picture.height.nearest(),
            );
            gl.uniform_2_f32(
                self.atlas_size.as_ref(),
                atlas.width.nearest(),
                atlas.height.nearest(),
            );
            gl.bind_vertex_array(Some(self.vao));
            gl.draw_arrays_instanced(
                glow::TRIANGLE_STRIP,
                0,
                4,
                picture.instances.len().nearest(),
            );
        }
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        // Without its context current the objects go when it does.
        if self.target.current().is_err() {
            return;
        }
        // SAFETY: the context is current; these are this renderer's own
        // objects.
        unsafe {
            self.gl.delete_program(self.program);
            self.gl.delete_vertex_array(self.vao);
            self.gl.delete_buffer(self.instances);
            self.gl.delete_texture(self.texture);
        }
    }
}
