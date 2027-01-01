//! Where the pointer is on the grid, and what moving it does: a report to
//! the program that asked for the mouse, or a longer selection.

use alacritty_terminal::{
    index::{Column, Point, Side},
    term::{TermMode, cell::Cell, viewport_to_point},
};
use derisk_nearest::Nearest;
use winit::dpi::PhysicalPosition;

use super::App;
use crate::{
    frame::bidi::Order,
    input::{self, Button},
};

impl App<'_> {
    /// The cell under the pointer, in grid coordinates, and which half of it.
    pub(super) fn cell_at(&self, position: PhysicalPosition<f64>) -> (Point, Side) {
        let cell = self.glyphs.fonts.cell();
        let pad = f64::from(self.layout.padding);
        let x = (position.x - pad).max(0.0);
        let y = (position.y - pad).max(0.0);
        let (right, down) = (self.layout.columns - 1, self.layout.lines - 1);
        let column = right.min((x / f64::from(cell.width)).nearest());
        let line = down.min((y / f64::from(cell.height)).nearest());
        let left = x % f64::from(cell.width) < f64::from(cell.width) / 2.0;
        let offset = self.term.grid().display_offset();
        let mut point = viewport_to_point(offset, Point::new(line, Column(column)));
        let row = &self.term.grid()[point.line];
        let cells: Vec<&Cell> = (0..row.len()).map(|at| &row[Column(at)]).collect();
        // In text read from right to left, a letter starts on its right.
        let mut reversed = false;
        if let Some(order) = Order::of(&cells) {
            point.column = Column(order.cell(column));
            reversed = order.reversed(point.column.0);
        }
        let side = if left == reversed {
            Side::Right
        } else {
            Side::Left
        };
        (point, side)
    }

    /// The pointer's cell as a mouse report wants it: viewport line and
    /// column.
    pub(super) fn report_at(&self) -> (usize, usize) {
        let (point, _) = self.cell_at(self.pointer);
        let offset: i32 = self.term.grid().display_offset().nearest();
        (point.column.0, (point.line.0 + offset).nearest())
    }

    /// Whether the program wants the mouse; Shift keeps it for selecting.
    pub(super) fn reporting(&self) -> bool {
        self.term.mode().intersects(TermMode::MOUSE_MODE) && !self.modifiers.shift_key()
    }

    pub(super) fn pointer_moved(&mut self, position: PhysicalPosition<f64>) {
        let before = self.cell_at(self.pointer).0;
        self.pointer = position;
        let (point, side) = self.cell_at(position);
        if self.reporting() {
            let mode = *self.term.mode();
            let moved = point != before;
            let button = self.held.unwrap_or(Button::Left);
            // Motion with no button held is only for programs asking for
            // every motion (1003); with one held, for drag reports too.
            let wanted = self.held.is_some() || mode.contains(TermMode::MOUSE_MOTION);
            if moved && wanted {
                let (column, line) = self.report_at();
                let code = if self.held.is_some() {
                    button
                } else {
                    Button::Left
                };
                if let Some(mut bytes) =
                    input::mouse(code, true, true, column, line, self.modifiers, mode)
                {
                    if self.held.is_none() {
                        // Motion without a button reports button 3.
                        patch_no_button(&mut bytes);
                    }
                    self.send(bytes);
                }
            }
            return;
        }
        if self.held == Some(Button::Left)
            && let Some(selection) = &mut self.term.selection
        {
            selection.update(point, side);
            self.redraw();
        }
    }
}

/// Turns a motion report's button into "none held" (3), as xterm sends it.
fn patch_no_button(bytes: &mut Vec<u8>) {
    if bytes.starts_with(b"\x1b[<") {
        // SGR: the code is the first number; 32 (motion) + 0 → 35.
        let text = String::from_utf8_lossy(&bytes[3..]).into_owned();
        if let Some((code, rest)) = text.split_once(';')
            && let Ok(code) = code.parse::<u8>()
        {
            *bytes = format!("\x1b[<{};{rest}", (code & !3) | 3).into_bytes();
        }
    } else if bytes.len() == 6 {
        bytes[3] = ((bytes[3] - 32) & !3 | 3) + 32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motion_without_a_button_reports_button_three() {
        let mut sgr = b"\x1b[<32;4;2M".to_vec();
        patch_no_button(&mut sgr);
        assert_eq!(sgr, b"\x1b[<35;4;2M".to_vec());
        let mut normal = vec![0x1b, b'[', b'M', 32 + 32, 40, 40];
        patch_no_button(&mut normal);
        assert_eq!(normal[3], 32 + 35);
    }
}
