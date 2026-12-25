//! One row of the grid: its backgrounds, glyphs and lines.

use alacritty_terminal::{term::cell::Flags, vte::ansi::Rgb};

use super::{Frame, Layout, Quad};
use crate::{
    atlas::Glyphs,
    font::{self, Style},
};

/// What the frame needs from a cell, copied out of the grid so a row can be
/// looked ahead in.
pub(super) struct Item {
    pub(super) column: usize,
    pub(super) c: char,
    pub(super) flags: Flags,
    pub(super) fg: Rgb,
    pub(super) bg: Rgb,
    pub(super) zerowidth: Vec<char>,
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
    let (width, height) = (u32::from(cell.width), u32::from(cell.height));
    let y = layout.top(line, cell);
    for (k, item) in row.iter().enumerate() {
        let x = layout.left(item.column, cell);
        // Backgrounds of neighbouring cells in the same colour become one
        // rectangle, so a coloured status line is one quad, not a hundred.
        if item.bg != frame.clear {
            match frame.rects.last_mut() {
                Some(last)
                    if last.atlas.is_none()
                        && last.color == item.bg
                        && last.y == y
                        && last.right() == x
                        && last.height == height =>
                {
                    last.width += width;
                }
                _ => frame.rects.push(Quad {
                    x,
                    y,
                    width,
                    height,
                    atlas: None,
                    color: item.bg,
                }),
            }
        }
        if item.flags.contains(Flags::WIDE_CHAR_SPACER) {
            continue;
        }

        let style = Style::new(
            item.flags.contains(Flags::BOLD),
            item.flags.contains(Flags::ITALIC),
        );
        let span: u8 = if item.flags.contains(Flags::WIDE_CHAR) {
            2
        } else if font::is_icon(item.c)
            && row.get(k + 1).is_some_and(|next| {
                next.column == item.column + 1
                    && next.c == ' '
                    && next.bg == item.bg
                    && next.zerowidth.is_empty()
            })
        {
            // An icon with room after it may use it (the module docs).
            2
        } else {
            1
        };
        if item.c != ' ' && item.c != '\t' {
            for (k, c) in std::iter::once(item.c)
                .chain(item.zerowidth.iter().copied())
                .enumerate()
            {
                if let Some(slot) = glyphs.get(c, style, span) {
                    // A combining mark has no advance of its own and sits
                    // left of its origin, over where the letter before it
                    // ended; here that origin is the letter's, so it moves
                    // over by a cell.
                    let shift = if k > 0 && slot.left < 0 {
                        i32::from(cell.width)
                    } else {
                        0
                    };
                    frame.glyphs.push(Quad {
                        x: x + shift + slot.left,
                        y: y + cell.baseline - slot.top,
                        width: slot.width,
                        height: slot.height,
                        atlas: Some((slot.x, slot.y)),
                        color: item.fg,
                    });
                }
            }
        }

        let width = width
            * if item.flags.contains(Flags::WIDE_CHAR) {
                2
            } else {
                1
            };
        let stroke = i32::from(cell.stroke);
        let mut line = |dy: i32| {
            frame.rects.push(Quad {
                x,
                y: y + dy,
                width,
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
