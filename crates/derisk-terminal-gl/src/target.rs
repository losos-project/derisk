//! The window, and the OpenGL context and surface that draw into it.

use std::{num::NonZeroU32, rc::Rc};

use glutin::{
    config::{Config, ConfigTemplateBuilder, GlConfig},
    context::{ContextApi, ContextAttributesBuilder, PossiblyCurrentContext, Version},
    display::{GetGlDisplay, GlDisplay},
    prelude::{GlContext, GlSurface, NotCurrentGlContext, PossiblyCurrentGlContext},
    surface::{Surface, SurfaceAttributesBuilder, SwapInterval, WindowSurface},
};
use glutin_winit::{DisplayBuilder, GlWindow};
use raw_window_handle::HasWindowHandle;
use winit::{
    event_loop::{ActiveEventLoop, OwnedDisplayHandle},
    window::{Window, WindowAttributes},
};

use crate::{DrawError, Error, Failure};

/// What is drawn into. The fields are dropped in this order: EGL's objects
/// point at the window, and all of them use the connection to the display.
pub(crate) struct Target {
    surface: Surface<WindowSurface>,
    context: PossiblyCurrentContext,
    window: Rc<Window>,
    _display: OwnedDisplayHandle,
}

impl Target {
    /// Opens a window and gives it a context, current on this thread.
    pub(crate) fn open(
        event_loop: &ActiveEventLoop,
        attributes: WindowAttributes,
    ) -> Result<Self, Failure> {
        let template = ConfigTemplateBuilder::new();
        let (window, config) = DisplayBuilder::new()
            .with_window_attributes(Some(attributes))
            .build(event_loop, template, Self::fewest_samples)
            .map_err(|e| (None, Error::Display(e.to_string())))?;
        let Some(window) = window.map(Rc::new) else {
            return Err((None, Error::Display("no window".into())));
        };
        Self::new(window.clone(), &config, event_loop.owned_display_handle())
            .map_err(|error| (Some(window), error))
    }

    /// The config to draw with. Any opaque one will do: the terminal paints
    /// every pixel. A display always has one.
    fn fewest_samples(configs: Box<dyn Iterator<Item = Config> + '_>) -> Config {
        configs
            .min_by_key(GlConfig::num_samples)
            .expect("EGL reported a display with no configs")
    }

    fn new(
        window: Rc<Window>,
        config: &Config,
        owned_display: OwnedDisplayHandle,
    ) -> Result<Self, Error> {
        let display = config.display();
        let handle = window
            .window_handle()
            .map_err(|e| Error::Surface(e.to_string()))?
            .as_raw();
        let version = |api| ContextAttributesBuilder::new().with_context_api(api);
        let gles = version(ContextApi::Gles(Some(Version::new(3, 0)))).build(Some(handle));
        let desktop = version(ContextApi::OpenGl(Some(Version::new(3, 3)))).build(Some(handle));
        // SAFETY: the handle is the live window's. The window is kept beside
        // the context and dropped after it.
        let context = unsafe {
            display
                .create_context(config, &gles)
                .or_else(|_| display.create_context(config, &desktop))
        }
        .map_err(|e| Error::Context(Box::new(e)))?;
        let attributes = window
            .build_surface_attributes(SurfaceAttributesBuilder::default())
            .map_err(|e| Error::Surface(e.to_string()))?;
        // SAFETY: as above, the window outlives the surface.
        let surface = unsafe { display.create_window_surface(config, &attributes) }
            .map_err(|e| Error::Surface(e.to_string()))?;
        let context = context
            .make_current(&surface)
            .map_err(|e| Error::Context(Box::new(e)))?;
        // Wait for the compositor's frame: one swap per displayed frame is
        // what keeps a flood of output from drawing frames nobody sees.
        let _ = surface.set_swap_interval(&context, SwapInterval::Wait(NonZeroU32::MIN));
        Ok(Self {
            surface,
            context,
            window,
            _display: owned_display,
        })
    }

    /// The window that is drawn into.
    pub(crate) fn window(&self) -> &Rc<Window> {
        &self.window
    }

    /// Whether the context is OpenGL ES rather than desktop OpenGL.
    pub(crate) fn is_es(&self) -> bool {
        matches!(self.context.context_api(), ContextApi::Gles(_))
    }

    /// OpenGL's functions. They may only be called after [`Self::current`].
    ///
    /// # Safety
    ///
    /// The context must be current.
    pub(crate) unsafe fn functions(&self) -> glow::Context {
        let display = self.context.display();
        // SAFETY: the context is current, and EGL gives the
        // function of each name glow asks for.
        unsafe { glow::Context::from_loader_function_cstr(|name| display.get_proc_address(name)) }
    }

    /// Makes the context current on this thread unless it is already, which
    /// only asks EGL. Something else on the thread may use OpenGL too.
    pub(crate) fn current(&self) -> Result<(), DrawError> {
        if self.context.is_current() && self.surface.is_current(&self.context) {
            return Ok(());
        }
        self.context
            .make_current(&self.surface)
            .map_err(DrawError::Current)
    }

    /// Follows the window's size.
    pub(crate) fn resize(&self) {
        self.window.resize_surface(&self.surface, &self.context);
    }

    /// Shows what was drawn.
    pub(crate) fn show(&self) -> Result<(), DrawError> {
        self.window.pre_present_notify();
        self.surface
            .swap_buffers(&self.context)
            .map_err(DrawError::Swap)
    }
}

impl Drop for Target {
    /// EGL keeps a current surface after it is destroyed, until the thread
    /// lets go of it. That would be after the window is gone.
    fn drop(&mut self) {
        if self.context.is_current() {
            let _ = self.context.make_not_current_in_place();
        }
    }
}
