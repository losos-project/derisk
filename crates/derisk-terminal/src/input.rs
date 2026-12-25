//! Keys and the mouse, as the bytes a program in a terminal expects.
//!
//! What xterm sends is what every program reads: control characters for
//! Ctrl with a letter, an escape before a key pressed with Alt, `CSI`
//! sequences with xterm's modifier parameter for the cursor keys, Home, End,
//! the editing keys and the function keys, and `SS3` for the cursor keys
//! when the program has asked for application cursor mode.

mod mouse;

pub use mouse::{Button, mouse};

use alacritty_terminal::term::TermMode;
use winit::keyboard::{Key, ModifiersState, NamedKey};

/// xterm's modifier parameter: 1, plus 1 for Shift, 2 for Alt, 4 for Ctrl.
fn parameter(modifiers: ModifiersState) -> u8 {
    1 + u8::from(modifiers.shift_key())
        + 2 * u8::from(modifiers.alt_key())
        + 4 * u8::from(modifiers.control_key())
}

/// The bytes for `key` (with the text it typed, if any), or `None` for a
/// key that sends nothing, such as Shift alone.
#[must_use]
pub fn encode(
    key: &Key,
    text: Option<&str>,
    modifiers: ModifiersState,
    mode: TermMode,
) -> Option<Vec<u8>> {
    let app_cursor = mode.contains(TermMode::APP_CURSOR);
    let modified = modifiers.shift_key() || modifiers.alt_key() || modifiers.control_key();
    // A cursor key: `CSI 1;m X` with modifiers, else `SS3 X` in application
    // mode and `CSI X` outside it.
    let cursor = |letter: u8| -> Vec<u8> {
        if modified {
            format!("\x1b[1;{}{}", parameter(modifiers), letter as char).into_bytes()
        } else if app_cursor {
            vec![0x1b, b'O', letter]
        } else {
            vec![0x1b, b'[', letter]
        }
    };
    // An editing or function key: `CSI n ~`, or `CSI n;m ~`.
    let tilde = |n: u8| -> Vec<u8> {
        if modified {
            format!("\x1b[{n};{}~", parameter(modifiers)).into_bytes()
        } else {
            format!("\x1b[{n}~").into_bytes()
        }
    };
    // F1 to F4 are `SS3 P` to `SS3 S`, or `CSI 1;m P` with modifiers.
    let pf = |letter: u8| -> Vec<u8> {
        if modified {
            format!("\x1b[1;{}{}", parameter(modifiers), letter as char).into_bytes()
        } else {
            vec![0x1b, b'O', letter]
        }
    };
    let alt = |mut bytes: Vec<u8>| {
        if modifiers.alt_key() {
            bytes.insert(0, 0x1b);
        }
        bytes
    };
    let bytes = match key {
        Key::Named(named) => match named {
            NamedKey::Enter => alt(vec![b'\r']),
            NamedKey::Tab if modifiers.shift_key() => b"\x1b[Z".to_vec(),
            NamedKey::Tab => alt(vec![b'\t']),
            // DEL, as every terminal emulator now sends; Ctrl+Backspace is
            // BS, which shells and editors read as deleting a word.
            NamedKey::Backspace if modifiers.control_key() => alt(vec![0x08]),
            NamedKey::Backspace => alt(vec![0x7f]),
            NamedKey::Escape => alt(vec![0x1b]),
            NamedKey::Space if modifiers.control_key() => alt(vec![0]),
            NamedKey::Space => alt(vec![b' ']),
            NamedKey::ArrowUp => cursor(b'A'),
            NamedKey::ArrowDown => cursor(b'B'),
            NamedKey::ArrowRight => cursor(b'C'),
            NamedKey::ArrowLeft => cursor(b'D'),
            NamedKey::Home => cursor(b'H'),
            NamedKey::End => cursor(b'F'),
            NamedKey::Insert => tilde(2),
            NamedKey::Delete => tilde(3),
            NamedKey::PageUp => tilde(5),
            NamedKey::PageDown => tilde(6),
            NamedKey::F1 => pf(b'P'),
            NamedKey::F2 => pf(b'Q'),
            NamedKey::F3 => pf(b'R'),
            NamedKey::F4 => pf(b'S'),
            NamedKey::F5 => tilde(15),
            NamedKey::F6 => tilde(17),
            NamedKey::F7 => tilde(18),
            NamedKey::F8 => tilde(19),
            NamedKey::F9 => tilde(20),
            NamedKey::F10 => tilde(21),
            NamedKey::F11 => tilde(23),
            NamedKey::F12 => tilde(24),
            _ => {
                return text
                    .filter(|t| !t.is_empty())
                    .map(|t| alt(t.as_bytes().to_vec()));
            }
        },
        Key::Character(c) => {
            if modifiers.control_key()
                && let Some(control) = control(c)
            {
                alt(vec![control])
            } else {
                // With Alt the layout's text may already be something else
                // (macOS-style option characters); the key's own character
                // is what Alt is meant to prefix.
                let typed = if modifiers.alt_key() {
                    Some(c.as_str())
                } else {
                    text
                };
                alt(typed.unwrap_or(c.as_str()).as_bytes().to_vec())
            }
        }
        _ => return None,
    };
    Some(bytes)
}

/// The control character Ctrl makes of `key`: Ctrl+A is 0x01 through Ctrl+Z
/// 0x1a, and Ctrl+@, [, \, ], ^ and _ the rest of C0, with the digits xterm
/// maps onto them.
fn control(key: &str) -> Option<u8> {
    let mut chars = key.chars();
    let c = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    Some(match c.to_ascii_lowercase() {
        c @ 'a'..='z' => c as u8 - b'a' + 1,
        '@' | '2' | ' ' => 0,
        '[' | '3' => 0x1b,
        '\\' | '4' => 0x1c,
        ']' | '5' => 0x1d,
        '^' | '6' => 0x1e,
        '_' | '7' | '/' | '-' => 0x1f,
        '8' | '?' => 0x7f,
        _ => return None,
    })
}

/// Text pasted into the terminal: bracketed when the program asked
/// (`ESC [200~` ... `ESC [201~`), with any end marker inside taken out so
/// pasted text cannot end the paste early and be run as typed; otherwise
/// with newlines as Enter.
#[must_use]
pub fn paste(text: &str, mode: TermMode) -> Vec<u8> {
    if mode.contains(TermMode::BRACKETED_PASTE) {
        let inner = text.replace("\x1b[201~", "");
        format!("\x1b[200~{inner}\x1b[201~").into_bytes()
    } else {
        text.replace("\r\n", "\r").replace('\n', "\r").into_bytes()
    }
}
