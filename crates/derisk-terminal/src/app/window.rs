//! Opening the window, with the renderer that draws it and its clipboard.

use std::rc::Rc;

use raw_window_handle::{HasDisplayHandle, RawDisplayHandle};
use winit::{
    dpi::LogicalSize,
    event_loop::ActiveEventLoop,
    window::{Window, WindowAttributes},
};

use super::{App, Renderer, screen::PADDING};
use crate::{Renderer as Choice, cpu, gpu};

impl App<'_> {
    pub(super) fn open(&mut self, event_loop: &ActiveEventLoop) {
        // The first window is sized for 80×24 at the theme's size; the cell
        // is measured at the logical size, before the scale factor is known.
        let cell = self.glyphs.fonts.cell();
        let size = LogicalSize::new(
            f64::from(80 * cell.width) + 2.0 * PADDING,
            f64::from(24 * cell.height) + 2.0 * PADDING,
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
                        tracing::info!("drawing on the GPU with {}", gpu.name);
                        (window, Some(Renderer::Gpu(Box::new(gpu))))
                    }
                    Err((window, error)) => {
                        tracing::info!("{error}; drawing in software");
                        match window
                            .map(Ok)
                            .unwrap_or_else(|| event_loop.create_window(attributes).map(Rc::new))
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
        self.clipboard = clipboard(&window);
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

/// The window's app ID on Wayland (its WM_CLASS on X11), which the
/// desktop entry names, so the shell shows the entry's name and icon.
fn with_app_id(attributes: WindowAttributes, app_id: &str) -> WindowAttributes {
    use winit::platform::{wayland::WindowAttributesExtWayland, x11::WindowAttributesExtX11};
    let attributes = WindowAttributesExtWayland::with_name(attributes, app_id, "");
    WindowAttributesExtX11::with_name(attributes, app_id, app_id)
}

/// The Wayland clipboard; none on X11, where derisk does not run.
fn clipboard(window: &Window) -> Option<smithay_clipboard::Clipboard> {
    match window.display_handle().ok()?.as_raw() {
        RawDisplayHandle::Wayland(handle) => {
            // SAFETY: the display is winit's connection, which lives as long
            // as the event loop; the clipboard is dropped with the App,
            // before the event loop is.
            Some(unsafe { smithay_clipboard::Clipboard::new(handle.display.as_ptr()) })
        }
        _ => None,
    }
}
