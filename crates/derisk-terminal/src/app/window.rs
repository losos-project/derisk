//! Opening the window, with the renderer that draws it and its clipboard.

use std::rc::Rc;

use derisk_terminal_clipboard::Clipboard;
use winit::{dpi::LogicalSize, event_loop::ActiveEventLoop, window::WindowAttributes};

use super::{App, Renderer, screen::PADDING};
use crate::{Renderer as Choice, cpu, gpu};

impl App<'_> {
    pub(super) fn open(&mut self, event_loop: &ActiveEventLoop) {
        // The first window is sized for 80×24 at the theme's size; the cell
        // is measured at the logical size, before the scale factor is known.
        let cell = self.glyphs.fonts.cell();
        let size = LogicalSize::new(
            80.0 * f64::from(cell.width) + 2.0 * PADDING,
            24.0 * f64::from(cell.height) + 2.0 * PADDING,
        );
        let attributes = with_app_id(
            WindowAttributes::default()
                .with_title(&self.name.title)
                .with_inner_size(size),
            &self.name.app_id,
        );
        let (window, renderer) = match self.choice {
            Choice::Software => match event_loop.create_window(attributes) {
                Ok(window) => (Rc::new(window), None),
                Err(error) => return fail(event_loop, &error),
            },
            choice => {
                match gpu::Renderer::new(event_loop, attributes.clone(), choice == Choice::Gpu) {
                    Ok((window, gpu)) => {
                        tracing::info!("drawing on the GPU with {}", gpu.name());
                        (window, Some(Renderer::Gpu(Box::new(gpu))))
                    }
                    Err((window, error)) => {
                        tracing::info!("{error}; drawing in software");
                        match window
                            .map_or_else(|| event_loop.create_window(attributes).map(Rc::new), Ok)
                        {
                            Ok(window) => (window, None),
                            Err(error) => return fail(event_loop, &error),
                        }
                    }
                }
            }
        };
        let renderer = match renderer {
            Some(renderer) => renderer,
            None => match cpu::Renderer::new(window.clone()) {
                Ok(cpu) => Renderer::Cpu(cpu),
                Err(error) => return fail(event_loop, &error),
            },
        };
        // None on X11, where derisk does not run.
        self.clipboard = Clipboard::new(event_loop.owned_display_handle());
        self.scale = window.scale_factor();
        self.glyphs.resize(self.font_size());
        self.renderer = Some(renderer);
        self.window = Some(window);
        self.relayout();
    }
}

/// Logs why there is no window and ends the event loop.
fn fail(event_loop: &ActiveEventLoop, error: &dyn std::fmt::Display) {
    tracing::error!("no window: {error}");
    event_loop.exit();
}

/// The window's app ID on Wayland (its `WM_CLASS` on X11), which the
/// desktop entry names, so the shell shows the entry's name and icon.
fn with_app_id(attributes: WindowAttributes, app_id: &str) -> WindowAttributes {
    use winit::platform::{wayland::WindowAttributesExtWayland, x11::WindowAttributesExtX11};
    let attributes = WindowAttributesExtWayland::with_name(attributes, app_id, "");
    WindowAttributesExtX11::with_name(attributes, app_id, app_id)
}
