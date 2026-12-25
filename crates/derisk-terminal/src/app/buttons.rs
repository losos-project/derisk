//! The mouse buttons and the wheel: reported to a program that asked for the
//! mouse, else selecting, pasting and scrolling.

use std::time::Instant;

use alacritty_terminal::{
    grid::Scroll,
    selection::{Selection, SelectionType},
    term::TermMode,
};
use derisk_nearest::Nearest;
use winit::{
    event::{ElementState, MouseButton, MouseScrollDelta},
    keyboard::{Key, ModifiersState, NamedKey},
};

use super::App;
use crate::input::{self, Button};

impl App<'_> {
    pub(super) fn mouse_button(&mut self, state: ElementState, button: MouseButton) {
        let button = match button {
            MouseButton::Left => Button::Left,
            MouseButton::Middle => Button::Middle,
            MouseButton::Right => Button::Right,
            _ => return,
        };
        let pressed = state == ElementState::Pressed;
        self.held = pressed.then_some(button);
        if self.reporting() {
            let (column, line) = self.report_at();
            if let Some(bytes) = input::mouse(
                button,
                pressed,
                false,
                column,
                line,
                self.modifiers,
                *self.term.mode(),
            ) {
                self.send(bytes);
            }
            return;
        }
        match (button, pressed) {
            (Button::Left, true) => {
                let (point, side) = self.cell_at(self.pointer);
                let now = Instant::now();
                let count = match self.last_click {
                    Some((at, p, n)) if p == point && now.duration_since(at).as_millis() < 400 => {
                        n % 3 + 1
                    }
                    _ => 1,
                };
                self.last_click = Some((now, point, count));
                let kind = match count {
                    1 => SelectionType::Simple,
                    2 => SelectionType::Semantic,
                    _ => SelectionType::Lines,
                };
                self.term.selection = Some(Selection::new(kind, point, side));
                self.redraw();
            }
            (Button::Left, false) => {
                // What is selected becomes the primary selection, which a
                // middle click pastes, here or in any other app.
                if let (Some(text), Some(clipboard)) =
                    (self.term.selection_to_string(), &self.clipboard)
                    && !text.is_empty()
                {
                    clipboard.store_primary(text);
                }
            }
            (Button::Middle, true) => {
                if let Some(text) = self.clipboard.as_ref().and_then(|c| c.load_primary().ok()) {
                    self.send(input::paste(&text, *self.term.mode()));
                }
            }
            _ => {}
        }
    }

    pub(super) fn wheel(&mut self, delta: MouseScrollDelta) {
        let cell = f64::from(self.glyphs.fonts.cell().height);
        self.scrolled += match delta {
            MouseScrollDelta::LineDelta(_, y) => f64::from(y) * 3.0,
            MouseScrollDelta::PixelDelta(p) => p.y / cell,
        };
        let lines: i32 = self.scrolled.nearest();
        self.scrolled -= f64::from(lines);
        if lines == 0 {
            return;
        }
        let mode = *self.term.mode();
        if self.reporting() {
            let (column, line) = self.report_at();
            let button = if lines > 0 {
                Button::WheelUp
            } else {
                Button::WheelDown
            };
            for _ in 0..lines.unsigned_abs() {
                if let Some(bytes) =
                    input::mouse(button, true, false, column, line, self.modifiers, mode)
                {
                    self.send(bytes);
                }
            }
        } else if mode.contains(TermMode::ALT_SCREEN | TermMode::ALTERNATE_SCROLL) {
            // A full-screen program without mouse reporting (less, man)
            // scrolls with the cursor keys.
            let key = Key::Named(if lines > 0 {
                NamedKey::ArrowUp
            } else {
                NamedKey::ArrowDown
            });
            for _ in 0..lines.unsigned_abs() {
                if let Some(bytes) = input::encode(&key, None, ModifiersState::empty(), mode) {
                    self.send(bytes);
                }
            }
        } else {
            self.term.scroll_display(Scroll::Delta(lines));
            self.redraw();
        }
    }
}
