//! The visible grid, turned into the frame row by row, with the cursor over
//! it.

use alacritty_terminal::{
    grid::Indexed,
    index::Point,
    selection::SelectionRange,
    term::{
        RenderableCursor,
        cell::{Cell, Flags},
        color::Colors,
        point_to_viewport,
    },
    vte::ansi::{Color, CursorShape, NamedColor, Rgb},
};
use derisk_nearest::Nearest;
use swash::text::Codepoint as _;

use super::{
    Frame, Layout, Look, Quad,
    bidi::Order,
    color::{cell_colors, resolve},
    row::{Item, draw_row},
};
use crate::{atlas::Glyphs, font};

/// What the emulator shows, and how it is to look.
pub(super) struct Grid<'a> {
    /// The visible cells, line by line.
    pub(super) cells: Vec<Indexed<&'a Cell>>,
    pub(super) selection: Option<SelectionRange>,
    pub(super) cursor: RenderableCursor,
    /// How many lines the view is scrolled back.
    pub(super) display_offset: usize,
    pub(super) colors: &'a Colors,
    pub(super) look: &'a Look<'a>,
    pub(super) layout: Layout,
}

impl Grid<'_> {
    /// Draws all of it into `frame`, in place of what was there.
    pub(super) fn fill(&self, frame: &mut Frame, glyphs: &mut Glyphs) {
        let cell = glyphs.fonts.cell();
        frame.width = self.layout.width;
        frame.height = self.layout.height;
        frame.clear = self.named(NamedColor::Background);
        frame.rects.clear();
        frame.glyphs.clear();

        let same_line = |a: &Indexed<&Cell>, b: &Indexed<&Cell>| a.point.line == b.point.line;
        for line in self.cells.chunk_by(same_line) {
            if let Some(at) = self.in_view(Point::new(line[0].point.line, 0_usize.into())) {
                let order = Order::of(&line.iter().map(|c| c.cell).collect::<Vec<_>>());
                let row: Vec<Item> = line
                    .iter()
                    .map(|indexed| self.item(indexed, order.as_ref()))
                    .collect();
                draw_row(frame, &row, at.line, self.layout, glyphs);
            }
        }
        if let Some(at) = self.cursor_at()
            && !self.solid_cursor()
        {
            self.draw_cursor(frame, at, cell);
        }
    }

    fn named(&self, color: NamedColor) -> Rgb {
        resolve(Color::Named(color), self.colors, self.look.palette)
    }

    /// Where a point of the grid is in the window, if it is in view.
    fn in_view(&self, point: Point) -> Option<Point<usize>> {
        point_to_viewport(self.display_offset, point)
    }

    /// Where the cursor is, unless it is hidden.
    fn cursor_at(&self) -> Option<Point<usize>> {
        self.in_view(self.cursor.point)
            .filter(|_| self.cursor.shape != CursorShape::Hidden)
    }

    /// Whether the cursor is drawn by colouring its cell, as a block is.
    /// Every other shape, and the block when the window is not focused, is
    /// drawn over the text.
    fn solid_cursor(&self) -> bool {
        self.look.focused && self.cursor.shape == CursorShape::Block
    }

    /// A cell with the colours and the column it is shown in.
    fn item(&self, indexed: &Indexed<&Cell>, order: Option<&Order>) -> Item {
        let (mut fg, mut bg) = cell_colors(indexed.cell, self.colors, self.look.palette);
        if self.selection.is_some_and(|s| s.contains(indexed.point)) {
            bg = self.look.selection;
        }
        // The cursor on a wide character covers both of its cells.
        let mut point = indexed.point;
        if indexed.cell.flags.contains(Flags::WIDE_CHAR_SPACER) && point.column.0 > 0 {
            point.column -= 1;
        }
        let under_cursor = self.solid_cursor()
            && self.cursor_at().is_some()
            && self.cursor_at() == self.in_view(point);
        if under_cursor {
            fg = self.named(NamedColor::Background);
            bg = self.named(NamedColor::Cursor);
        }
        if indexed.cell.flags.contains(Flags::HIDDEN) {
            fg = bg;
        }
        let column = indexed.point.column.0;
        // A bracket opens the other way in text read from right to left.
        let mirrored = order
            .filter(|order| order.reversed(column))
            .and_then(|_| indexed.cell.c.mirror());
        Item {
            column: order.map_or(column, |order| order.column(column)),
            c: mirrored.unwrap_or(indexed.cell.c),
            flags: indexed.cell.flags,
            fg,
            bg,
            zerowidth: indexed.cell.zerowidth().map_or_default(<[char]>::to_vec),
        }
    }

    /// Draws the cursor over the text at `at`.
    fn draw_cursor(&self, frame: &mut Frame, at: Point<usize>, cell: font::Cell) {
        let line: Vec<&Cell> = self
            .cells
            .iter()
            .filter(|c| c.point.line == self.cursor.point.line)
            .map(|c| c.cell)
            .collect();
        let order = Order::of(&line);
        let column = |at: usize| order.as_ref().map_or(at, |order| order.column(at));
        let reversed = order.as_ref().is_some_and(|o| o.reversed(at.column.0));
        let wide = line
            .get(at.column.0)
            .is_some_and(|c| c.flags.contains(Flags::WIDE_CHAR));
        let first = column(at.column.0);
        let first = if wide {
            first.min(column(at.column.0 + 1))
        } else {
            first
        };
        let (x, y) = (
            self.layout.left(first, cell),
            self.layout.top(at.line, cell),
        );
        let width = u32::from(cell.width) * if wide { 2 } else { 1 };
        let height = u32::from(cell.height);
        let bottom = y + i32::from(cell.height);
        let thick = cell.stroke.max(2);
        let color = self.named(NamedColor::Cursor);
        let mut rect = |x: i32, y: i32, width: u32, height: u32| {
            frame.rects.push(Quad {
                x,
                y,
                width,
                height,
                atlas: None,
                color,
            });
        };
        match self.cursor.shape {
            CursorShape::Beam => {
                // Before the letter, which is on its right in such text.
                let end: i32 = width.nearest();
                let end = if reversed { end - i32::from(thick) } else { 0 };
                rect(x + end, y, thick.into(), height);
            }
            CursorShape::Underline => rect(x, bottom - i32::from(thick), width, thick.into()),
            // Hollow: the block's outline, which is also how an unfocused
            // window shows where its cursor is.
            _ => {
                let thin = thick / 2;
                let right: i32 = width.nearest();
                rect(x, y, width, thin.into());
                rect(x, bottom - i32::from(thin), width, thin.into());
                rect(x, y, thin.into(), height);
                rect(x + right - i32::from(thin), y, thin.into(), height);
            }
        }
    }
}
