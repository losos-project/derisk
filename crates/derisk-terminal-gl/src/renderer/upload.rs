//! Sending the atlas and the rectangles to the GPU.

use derisk_nearest::Nearest;
use glow::HasContext;

use super::Renderer;
use crate::{Atlas, DrawError, Instance};

impl Renderer {
    /// Sends the atlas, or only `changed` when the GPU has one of its size.
    ///
    /// # Safety
    ///
    /// The context must be current, and `changed` what this atlas's
    /// `changed_bytes` gave: that checks every length.
    pub(super) unsafe fn upload_atlas(
        &self,
        atlas: &Atlas<'_>,
        changed: Option<&[u8]>,
        same_size: bool,
    ) {
        let gl = &self.gl;
        let (width, height) = (atlas.width.nearest(), atlas.height.nearest());
        // SAFETY: the context is current.
        unsafe { gl.bind_texture(glow::TEXTURE_2D, Some(self.texture)) };
        if !same_size {
            // SAFETY: as above, and OpenGL reads `width * height` bytes,
            // as many as there are, with no padding between rows.
            unsafe {
                gl.tex_image_2d(
                    glow::TEXTURE_2D,
                    0,
                    glow::R8.cast_signed(),
                    width,
                    height,
                    0,
                    glow::RED,
                    glow::UNSIGNED_BYTE,
                    glow::PixelUnpackData::Slice(Some(atlas.pixels)),
                );
            }
        } else if let (Some(rows), Some(bytes)) = (&atlas.changed, changed) {
            // SAFETY: as above, for the rows that `bytes` was cut to.
            unsafe {
                gl.tex_sub_image_2d(
                    glow::TEXTURE_2D,
                    0,
                    0,
                    rows.start.nearest(),
                    width,
                    (rows.end - rows.start).nearest(),
                    glow::RED,
                    glow::UNSIGNED_BYTE,
                    glow::PixelUnpackData::Slice(Some(bytes)),
                );
            }
        }
    }

    /// Fills the instance buffer. Drawing reads it on the GPU without a
    /// length, so it must really be there.
    ///
    /// # Safety
    ///
    /// The context must be current.
    pub(super) unsafe fn upload_instances(&self, instances: &[Instance]) -> Result<(), DrawError> {
        let floats = instances.as_flattened();
        // SAFETY: the same memory, as the bytes it is made of; every byte of
        // an f32 is a u8.
        let bytes = unsafe {
            std::slice::from_raw_parts(floats.as_ptr().cast::<u8>(), size_of_val(floats))
        };
        let gl = &self.gl;
        // SAFETY: the context is current, and glow passes the length of
        // `bytes`. The first get_error forgets older errors.
        let error = unsafe {
            gl.get_error();
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.instances));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, glow::STREAM_DRAW);
            gl.get_error()
        };
        if error == glow::OUT_OF_MEMORY {
            return Err(DrawError::Memory(instances.len()));
        }
        Ok(())
    }
}
