//! One row of the grid: its backgrounds, glyphs and lines.

use alacritty_terminal::{term::cell::Flags, vte::ansi::Rgb};

use super::{Frame, Layout, Quad, cluster::Cluster};
use crate::{
    atlas::Glyphs,
    font::{self, Style},
};

/// What the frame needs from a cell, copied out of the grid so a row can be
/// looked ahead in.
pub(super) struct Item {
    /// The column it is drawn in.
    pub(super) column: usize,
    pub(super) c: char,
    pub(super) flags: Flags,
    pub(super) fg: Rgb,
    pub(super) bg: Rgb,
    pub(super) zerowidth: Vec<char>,
}

impl Item {
    /// Its character and the marks on it.
    pub(super) fn chars(&self) -> impl Iterator<Item = char> {
        std::iter::once(self.c).chain(self.zerowidth.iter().copied())
    }

    /// Whether the same letters are drawn for `other`, whatever its colours.
    pub(super) fn is_styled_as(&self, other: &Self) -> bool {
        let style = Flags::BOLD | Flags::ITALIC | Flags::HIDDEN;
        self.flags & style == other.flags & style
    }

    /// Whether an icon in the cell before may use this one as well.
    fn is_room_for(&self, icon: &Self) -> bool {
        self.column == icon.column + 1
            && self.c == ' '
            && self.bg == icon.bg
            && self.zerowidth.is_empty()
    }
}

/// Draws `row` as line `line` of the window.
pub(super) fn draw_row(
    frame: &mut Frame,
    row: &[Item],
    line: usize,
    layout: Layout,
    glyphs: &mut Glyphs,
) {
    let cell = glyphs.fonts.cell();
    let y = layout.top(line, cell);
    for item in row {
        let x = layout.left(item.column, cell);
        frame.fill_cell(item, x, y, cell);
        frame.rule_cell(item, x, y, cell);
    }
    let mut clusters = Cluster::of(row).into_iter().peekable();
    while let Some(cluster) = clusters.next() {
        let cells = cluster.cells();
        let first = &cells[0];
        // An icon with room after it may use it (the module docs).
        let room = font::is_icon(first.c)
            && clusters
                .peek()
                .is_some_and(|next| next.cells()[0].is_room_for(first));
        let span = if room { 2 } else { cells.len() };
        let style = Style::new(
            first.flags.contains(Flags::BOLD),
            first.flags.contains(Flags::ITALIC),
        );
        let left = cells.iter().map(|item| item.column).min();
        let text = cluster.into_text();
        if !matches!(text.as_str(), " " | "\t")
            && let Some(left) = left
            && let Some(slot) = glyphs.get(&text, style, span)
        {
            frame.glyphs.push(Quad {
                x: layout.left(left, cell) + slot.left,
                y: y + cell.baseline - slot.top,
                width: slot.width,
                height: slot.height,
                atlas: Some((slot.x, slot.y)),
                color: first.fg,
            });
        }
    }
}

impl Frame {
    /// The background of `item`. Neighbouring cells in the same colour
    /// become one rectangle, so a coloured status line is one quad, not a
    /// hundred.
    fn fill_cell(&mut self, item: &Item, x: i32, y: i32, cell: font::Cell) {
        if item.bg == self.clear {
            return;
        }
        let (width, height) = (u32::from(cell.width), u32::from(cell.height));
        match self.rects.last_mut() {
            Some(last)
                if last.atlas.is_none()
                    && last.color == item.bg
                    && last.y == y
                    && last.right() == x
                    && last.height == height =>
            {
                last.width += width;
            }
            _ => self.rects.push(Quad {
                x,
                y,
                width,
                height,
                atlas: None,
                color: item.bg,
            }),
        }
    }

    /// The lines under and through `item`.
    fn rule_cell(&mut self, item: &Item, x: i32, y: i32, cell: font::Cell) {
        let stroke = i32::from(cell.stroke);
        let mut line = |dy: i32| {
            self.rects.push(Quad {
                x,
                y: y + dy,
                width: cell.width.into(),
                height: cell.stroke.into(),
                atlas: None,
                color: item.fg,
            });
        };
        let underline = (cell.baseline + cell.underline).min(i32::from(cell.height) - stroke);
        if item.flags.intersects(Flags::ALL_UNDERLINES) {
            line(underline);
            if item.flags.contains(Flags::DOUBLE_UNDERLINE) {
                line(underline - 2 * stroke);
            }
        }
        if item.flags.contains(Flags::STRIKEOUT) {
            line(cell.baseline - i32::from(cell.height / 4));
        }
    }
}
