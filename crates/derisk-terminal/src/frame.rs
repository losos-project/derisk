//! The frame: what to draw, built once per redraw and handed to a renderer.
//!
//! This is the deferred half of the renderer. Output from the shell only
//! changes the grid; nothing is drawn while it arrives. When the compositor
//! asks for a frame, the visible grid is turned into one list of rectangles
//! (backgrounds, selection, underlines, the cursor) and one of glyph quads
//! pointing into the [`Atlas`](crate::atlas::Atlas), and the renderer draws
//! both lists in one pass. However much the shell printed in between, that
//! is one frame's work, and the GPU and software renderers draw exactly the
//! same frame.

mod color;
mod grid;
mod row;

use alacritty_terminal::{
    grid::Indexed,
    term::{RenderableContent, cell::Cell, color::COUNT},
    vte::ansi::Rgb,
};

use crate::{atlas::Glyphs, font};

/// A rectangle in window pixels, either solid or a glyph's alpha from the
/// atlas tinted with `color`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quad {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    /// The glyph's top-left in the atlas, `None` for a solid rectangle.
    pub atlas: Option<(u32, u32)>,
    pub color: Rgb,
}

/// One frame.
#[derive(Default)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    /// Behind everything: the theme's background, or what the shell set it
    /// to.
    pub clear: Rgb,
    /// Drawn first.
    pub rects: Vec<Quad>,
    /// Drawn over the rectangles.
    pub glyphs: Vec<Quad>,
}

/// Where the grid sits in the window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub width: u32,
    pub height: u32,
    /// Empty pixels left of and above the first cell.
    pub padding: u32,
    pub columns: usize,
    pub lines: usize,
}

impl Layout {
    /// The grid that fits `width`×`height` pixels with `padding` around it.
    #[must_use]
    pub fn fit(width: u32, height: u32, padding: u32, cell: font::Cell) -> Self {
        let inner = |side: u32| side.saturating_sub(2 * padding);
        Self {
            width,
            height,
            padding,
            columns: (inner(width) / cell.width).max(2) as usize,
            lines: (inner(height) / cell.height).max(1) as usize,
        }
    }
}

/// The selection colour, and whether the window has focus, which the
/// cursor's shape depends on.
pub struct Look<'a> {
    pub palette: &'a [Rgb; COUNT],
    pub selection: Rgb,
    pub focused: bool,
}

/// Builds the frame for `content` into `frame`, rasterising glyphs it has
/// not drawn before.
pub fn build(
    frame: &mut Frame,
    content: RenderableContent<'_>,
    look: &Look<'_>,
    glyphs: &mut Glyphs,
    layout: Layout,
) {
    let RenderableContent {
        display_iter,
        selection,
        cursor,
        display_offset,
        colors,
        mode: _,
    } = content;
    let cells: Vec<Indexed<&Cell>> = display_iter.collect();
    // Rasterising can fill the atlas, which then starts over and moves the
    // glyphs placed so far; building again places them all in the new one.
    for _ in 0..2 {
        let generation = glyphs.generation();
        grid::fill(
            frame,
            &cells,
            selection,
            cursor,
            display_offset,
            colors,
            look,
            glyphs,
            layout,
        );
        if glyphs.generation() == generation {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell() -> font::Cell {
        font::Cell {
            width: 8,
            height: 16,
            baseline: 12,
            underline: 2,
            stroke: 1,
        }
    }

    #[test]
    fn layout_fits_whole_cells_inside_the_padding() {
        let layout = Layout::fit(8 * 80 + 8, 16 * 24 + 8 + 5, 4, cell());
        assert_eq!((layout.columns, layout.lines), (80, 24));
        // A window too small for anything still has a cell to put the
        // cursor in.
        let tiny = Layout::fit(3, 3, 4, cell());
        assert_eq!((tiny.columns, tiny.lines), (2, 1));
    }
}
