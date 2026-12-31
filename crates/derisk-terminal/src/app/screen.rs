//! What the window shows: the grid fitted to its size, the theme and the zoom
//! it is drawn in, and drawing the frame.

use alacritty_terminal::term::test::TermSize;
use derisk_nearest::Nearest;

use super::{App, Renderer};
use crate::{
    atlas::Glyphs,
    frame::{self, Layout},
};

/// Width of the empty border around the grid, in logical pixels.
pub(super) const PADDING: f64 = 4.0;

impl App<'_> {
    /// Fits the grid to the window, telling the emulator and the shell if
    /// it changed.
    pub(super) fn relayout(&mut self) {
        let Some(window) = &self.window else { return };
        let size = window.inner_size();
        let padding = (PADDING * self.scale).round().nearest();
        let cell = self.glyphs.fonts.cell();
        let layout = Layout::fit(size.width, size.height, padding, cell);
        if (layout.columns, layout.lines) != (self.layout.columns, self.layout.lines)
            || self.layout.width == 0
        {
            self.term
                .resize(TermSize::new(layout.columns, layout.lines));
            crate::pty::resize(self.pty, layout.window_size(cell));
        }
        self.layout = layout;
        if let Some(Renderer::Gpu(gpu)) = &self.renderer {
            gpu.resize();
        }
        self.redraw();
    }

    /// Takes the published theme again if it changed.
    pub(super) fn follow_theme(&mut self) {
        let Some(look) = self.watch.poll() else {
            return;
        };
        if look == self.look {
            return;
        }
        let refont = look.family != self.look.family;
        let resize = look.size.to_bits() != self.look.size.to_bits();
        self.palette = look.palette();
        self.look = look;
        if refont {
            match crate::font::Fonts::new(&self.look.family, self.font_size()) {
                Ok(fonts) => self.glyphs = Glyphs::new(fonts),
                Err(error) => tracing::warn!("{}: {error}", self.look.family),
            }
        } else if resize {
            self.glyphs.resize(self.font_size());
        }
        self.relayout();
    }

    pub(super) fn set_zoom(&mut self, zoom: f32) {
        self.zoom = zoom.clamp(0.3, 4.0);
        self.glyphs.resize(self.font_size());
        self.relayout();
    }

    pub(super) fn draw(&mut self) {
        let Some(window) = self.window.clone() else {
            return;
        };
        self.show_menus();
        let look = frame::Look {
            palette: &self.palette,
            selection: self.look.selection,
            focused: self.focused,
        };
        frame::build(
            &mut self.frame,
            self.term.renderable_content(),
            &look,
            &mut self.glyphs,
            self.layout,
        );
        self.term.reset_damage();
        match &mut self.renderer {
            Some(Renderer::Gpu(gpu)) => gpu.draw(&self.frame, &mut self.glyphs.atlas),
            Some(Renderer::Cpu(cpu)) => {
                window.pre_present_notify();
                if let Err(error) = cpu.draw(&self.frame, &self.glyphs.atlas) {
                    tracing::warn!("{error}");
                }
            }
            None => {}
        }
    }
}
