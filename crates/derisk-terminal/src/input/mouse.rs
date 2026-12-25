//! The mouse, as the reports xterm sends.

use alacritty_terminal::term::TermMode;
use winit::keyboard::ModifiersState;

/// A mouse button, as mouse reporting numbers them.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Button {
    Left = 0,
    Middle = 1,
    Right = 2,
    WheelUp = 64,
    WheelDown = 65,
}

/// A mouse report for a program that asked for them, or `None` when it
/// did not ask for this kind of event. `motion` is a move with `button`
/// held; `pressed` is false for a release. Columns and lines start at 0.
#[must_use]
pub fn mouse(
    button: Button,
    pressed: bool,
    motion: bool,
    column: usize,
    line: usize,
    modifiers: ModifiersState,
    mode: TermMode,
) -> Option<Vec<u8>> {
    let wanted = if motion {
        mode.intersects(TermMode::MOUSE_DRAG | TermMode::MOUSE_MOTION)
    } else {
        mode.intersects(
            TermMode::MOUSE_REPORT_CLICK | TermMode::MOUSE_DRAG | TermMode::MOUSE_MOTION,
        )
    };
    if !wanted {
        return None;
    }
    let mut code = button as u8;
    if motion {
        code += 32;
    }
    code += 4 * u8::from(modifiers.shift_key())
        + 8 * u8::from(modifiers.alt_key())
        + 16 * u8::from(modifiers.control_key());
    if mode.contains(TermMode::SGR_MOUSE) {
        let end = if pressed { 'M' } else { 'm' };
        return Some(format!("\x1b[<{code};{};{}{end}", column + 1, line + 1).into_bytes());
    }
    // The original encoding: a release is button 3, and positions are one
    // byte each, so nothing past column 222 can be reported.
    if !pressed {
        code = (code & !3) | 3;
    }
    let place = |at: usize| u8::try_from(at + 33).ok();
    Some(vec![
        0x1b,
        b'[',
        b'M',
        32 + code,
        place(column)?,
        place(line)?,
    ])
}
