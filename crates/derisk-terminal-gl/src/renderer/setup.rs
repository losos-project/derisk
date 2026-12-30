//! Making everything the renderer keeps on the GPU.

use derisk_nearest::Nearest;
use glow::HasContext;

use super::Renderer;
use crate::{Error, Instance, shaders::program, target::Target};

/// Renderers whose `GL_RENDERER` says they rasterise on the CPU.
const SOFTWARE: [&str; 4] = ["llvmpipe", "softpipe", "swrast", "SwiftShader"];

impl Renderer {
    pub(super) fn with_target(target: Target, software_ok: bool) -> Result<Self, Error> {
        // SAFETY: `target` has just made the context current on this thread,
        // and nothing else runs on it before this returns.
        unsafe {
            let gl = target.functions();
            let name = gl.get_parameter_string(glow::RENDERER);
            if !software_ok && SOFTWARE.iter().any(|s| name.contains(s)) {
                return Err(Error::Software(name));
            }
            let program = program(&gl, target.is_es())?;
            let vao = gl.create_vertex_array().map_err(Error::Shader)?;
            let instances = gl.create_buffer().map_err(Error::Shader)?;
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(instances));
            // An Instance is the shaders' three vec4s, one after another.
            let bytes: i32 = size_of::<Instance>().nearest();
            for (location, offset) in (0..3).zip([0, 16, 32]) {
                gl.enable_vertex_attrib_array(location);
                gl.vertex_attrib_pointer_f32(location, 4, glow::FLOAT, false, bytes, offset);
                gl.vertex_attrib_divisor(location, 1);
            }
            let texture = gl.create_texture().map_err(Error::Shader)?;
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            // Glyph quads are placed on whole pixels at the size they were
            // rasterised at, so nearest sampling is exact, and never blurs.
            for (parameter, value) in [
                (glow::TEXTURE_MIN_FILTER, glow::NEAREST),
                (glow::TEXTURE_MAG_FILTER, glow::NEAREST),
                (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
            ] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, parameter, value.cast_signed());
            }
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            gl.use_program(Some(program));
            let viewport = gl.get_uniform_location(program, "viewport");
            let atlas_size = gl.get_uniform_location(program, "atlas_size");
            let sampler = gl.get_uniform_location(program, "atlas");
            gl.uniform_1_i32(sampler.as_ref(), 0);
            gl.enable(glow::BLEND);
            // The fragment shader outputs premultiplied colour.
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            Ok(Self {
                gl,
                program,
                vao,
                instances,
                texture,
                viewport,
                atlas_size,
                uploaded: None,
                name,
                target,
            })
        }
    }
}
