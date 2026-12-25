//! The visible grid, turned into the frame row by row, with the cursor over
//! it.

use alacritty_terminal::{
    grid::Indexed,
    index::Point,
    term::{
        cell::{Cell, Flags},
        color::Colors,
        point_to_viewport,
    },
    vte::ansi::{Color, CursorShape, NamedColor},
};

use super::{
    Frame, Layout, Look, Quad,
    color::{cell_colors, resolve},
    row::{Item, draw_row},
};
use crate::atlas::Glyphs;

#[allow(clippy::too_many_arguments)]
pub(super) fn fill(
    frame: &mut Frame,
    cells: &[Indexed<&Cell>],
    selection: Option<alacritty_terminal::selection::SelectionRange>,
    cursor: alacritty_terminal::term::RenderableCursor,
    display_offset: usize,
    colors: &Colors,
    look: &Look<'_>,
    glyphs: &mut Glyphs,
    layout: Layout,
) {
    let cell = glyphs.fonts.cell();
    let background = resolve(Color::Named(NamedColor::Background), colors, look.palette);
    let cursor_color = resolve(Color::Named(NamedColor::Cursor), colors, look.palette);
    frame.width = layout.width;
    frame.height = layout.height;
    frame.clear = background;
    frame.rects.clear();
    frame.glyphs.clear();

    let pad = layout.padding as i32;
    let (cw, ch) = (cell.width as i32, cell.height as i32);
    let cursor_at = point_to_viewport(display_offset, cursor.point)
        .filter(|_| cursor.shape != CursorShape::Hidden);
    // A block cursor is drawn by colouring its cell; every other shape, and
    // the block when the window is not focused, is drawn over the text.
    let solid_cursor = look.focused && cursor.shape == CursorShape::Block;

    let mut row: Vec<Item> = Vec::new();
    let mut i = 0;
    while i < cells.len() {
        let line = cells[i].point.line;
        row.clear();
        while i < cells.len() && cells[i].point.line == line {
            let indexed = &cells[i];
            let (mut fg, mut bg) = cell_colors(indexed.cell, colors, look.palette);
            let point = Point::new(indexed.point.line, indexed.point.column);
            if selection.is_some_and(|s| s.contains(point)) {
                bg = look.selection;
            }
            let at_cursor = cursor_at
                .is_some_and(|c| point_to_viewport(display_offset, point).is_some_and(|p| p == c));
            if at_cursor && solid_cursor {
                fg = background;
                bg = cursor_color;
            }
            if indexed.cell.flags.contains(Flags::HIDDEN) {
                fg = bg;
            }
            row.push(Item {
                column: indexed.point.column.0,
                c: indexed.cell.c,
                flags: indexed.cell.flags,
                fg,
                bg,
                zerowidth: indexed
                    .cell
                    .zerowidth()
                    .map(<[char]>::to_vec)
                    .unwrap_or_default(),
            });
            i += 1;
        }
        let Some(viewport) =
            point_to_viewport(display_offset, Point::new(line, Default::default()))
        else {
            continue;
        };
        let y = pad + viewport.line as i32 * ch;
        draw_row(frame, &row, y, background, cell, pad, glyphs);
    }

    if let Some(at) = cursor_at
        && !solid_cursor
    {
        let x = pad + at.column.0 as i32 * cw;
        let y = pad + at.line as i32 * ch;
        let wide = cells
            .iter()
            .find(|c| point_to_viewport(display_offset, c.point) == Some(at))
            .is_some_and(|c| c.cell.flags.contains(Flags::WIDE_CHAR));
        let width = cell.width * if wide { 2 } else { 1 };
        let thick = cell.stroke.max(2);
        let mut rect = |x: i32, y: i32, width: u32, height: u32| {
            frame.rects.push(Quad {
                x,
                y,
                width,
                height,
                atlas: None,
                color: cursor_color,
            });
        };
        match cursor.shape {
            CursorShape::Beam => rect(x, y, thick, cell.height),
            CursorShape::Underline => rect(x, y + ch - thick as i32, width, thick),
            // Hollow: the block's outline, which is also how an unfocused
            // window shows where its cursor is.
            _ => {
                let t = thick as i32 / 2;
                rect(x, y, width, t as u32);
                rect(x, y + ch - t, width, t as u32);
                rect(x, y, t as u32, cell.height);
                rect(x + width as i32 - t, y, t as u32, cell.height);
            }
        }
    }
}
