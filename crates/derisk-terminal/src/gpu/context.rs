//! Making the window, its OpenGL context and everything the renderer keeps
//! on the GPU.

use std::{num::NonZeroU32, rc::Rc};

use glow::HasContext;
use glutin::{
    config::{ConfigTemplateBuilder, GlConfig},
    context::{ContextApi, ContextAttributesBuilder, Version},
    display::{GetGlDisplay, GlDisplay},
    prelude::{GlSurface, NotCurrentGlContext},
    surface::SwapInterval,
};
use glutin_winit::{DisplayBuilder, GlWindow};
use raw_window_handle::HasWindowHandle;
use winit::{
    event_loop::ActiveEventLoop,
    window::{Window, WindowAttributes},
};

use super::{Error, Failure, Renderer, STRIDE, shaders::program};

/// Renderers whose `GL_RENDERER` says they rasterise on the CPU.
const SOFTWARE: [&str; 4] = ["llvmpipe", "softpipe", "swrast", "SwiftShader"];

impl Renderer {
    /// A window and a renderer for it. When the window was made but no GPU
    /// renderer could be, the window comes back with the error, so the
    /// software renderer can draw into it instead. A software GL counts as no
    /// GPU unless `software_ok`.
    #[allow(clippy::result_large_err)]
    pub fn new(
        event_loop: &ActiveEventLoop,
        attributes: WindowAttributes,
        software_ok: bool,
    ) -> Result<(Rc<Window>, Self), Failure> {
        let template = ConfigTemplateBuilder::new();
        let (window, config) = DisplayBuilder::new()
            .with_window_attributes(Some(attributes))
            .build(event_loop, template, |configs| {
                // Any opaque config: the terminal paints every pixel.
                configs
                    .reduce(|best, c| {
                        if c.num_samples() < best.num_samples() {
                            c
                        } else {
                            best
                        }
                    })
                    .expect("EGL reported a display with no configs")
            })
            .map_err(|e| (None, Error::Display(e.to_string())))?;
        let Some(window) = window.map(Rc::new) else {
            return Err((None, Error::Display("no window".into())));
        };
        match Self::with_window(&window, &config, software_ok) {
            Ok(renderer) => Ok((window, renderer)),
            Err(error) => Err((Some(window), error)),
        }
    }

    fn with_window(
        window: &Window,
        config: &glutin::config::Config,
        software_ok: bool,
    ) -> Result<Self, Error> {
        let display = config.display();
        let handle = window
            .window_handle()
            .map_err(|e| Error::Surface(e.to_string()))?
            .as_raw();
        let gles = ContextAttributesBuilder::new()
            .with_context_api(ContextApi::Gles(Some(Version::new(3, 0))))
            .build(Some(handle));
        let desktop = ContextAttributesBuilder::new()
            .with_context_api(ContextApi::OpenGl(Some(Version::new(3, 3))))
            .build(Some(handle));
        // SAFETY: the handle is the live window's, which outlives the
        // context: the renderer is dropped before the window it was given.
        let (context, es) = unsafe {
            match display.create_context(config, &gles) {
                Ok(context) => (context, true),
                Err(_) => (
                    display
                        .create_context(config, &desktop)
                        .map_err(Error::Context)?,
                    false,
                ),
            }
        };
        let attributes = window
            .build_surface_attributes(Default::default())
            .map_err(|e| Error::Surface(e.to_string()))?;
        // SAFETY: as above, the window outlives the surface.
        let surface = unsafe { display.create_window_surface(config, &attributes) }
            .map_err(|e| Error::Surface(e.to_string()))?;
        let context = context.make_current(&surface).map_err(Error::Context)?;
        // Wait for the compositor's frame: one swap per displayed frame is
        // what keeps a flood of output from drawing frames nobody sees.
        let _ = surface.set_swap_interval(&context, SwapInterval::Wait(NonZeroU32::MIN));

        // SAFETY: the context is current on this thread, and glow only calls
        // the functions it loads with it current.
        let gl = unsafe {
            glow::Context::from_loader_function_cstr(|name| display.get_proc_address(name))
        };
        // SAFETY: from here on every call is on the current context.
        unsafe {
            let name = gl.get_parameter_string(glow::RENDERER);
            if !software_ok && SOFTWARE.iter().any(|s| name.contains(s)) {
                return Err(Error::Software(name));
            }
            let program = program(&gl, es)?;
            let vao = gl.create_vertex_array().map_err(Error::Shader)?;
            let instances = gl.create_buffer().map_err(Error::Shader)?;
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(instances));
            for location in 0..3u32 {
                gl.enable_vertex_attrib_array(location);
                gl.vertex_attrib_pointer_f32(
                    location,
                    4,
                    glow::FLOAT,
                    false,
                    (STRIDE * 4) as i32,
                    (location * 16) as i32,
                );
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
                gl.tex_parameter_i32(glow::TEXTURE_2D, parameter, value as i32);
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
                scratch: Vec::new(),
                surface,
                context,
                name,
            })
        }
    }
}
