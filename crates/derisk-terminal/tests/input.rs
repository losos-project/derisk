//! Keys, pastes and the mouse, as the bytes a program in the terminal reads.

use alacritty_terminal::term::TermMode;
use derisk_terminal::input::{Button, encode, mouse, paste};
use winit::keyboard::{Key, ModifiersState, NamedKey};

fn chr(c: &str) -> Key {
    Key::Character(c.into())
}

const NONE: ModifiersState = ModifiersState::empty();
const CTRL: ModifiersState = ModifiersState::CONTROL;
const ALT: ModifiersState = ModifiersState::ALT;

#[test]
fn text_and_control_characters() {
    let mode = TermMode::empty();
    assert_eq!(
        encode(&chr("a"), Some("a"), NONE, mode),
        Some(b"a".to_vec())
    );
    assert_eq!(encode(&chr("c"), Some("c"), CTRL, mode), Some(vec![3]));
    assert_eq!(
        encode(&chr("C"), Some("C"), CTRL | ModifiersState::SHIFT, mode),
        Some(vec![3])
    );
    assert_eq!(encode(&chr("["), None, CTRL, mode), Some(vec![0x1b]));
    assert_eq!(
        encode(&chr("b"), Some("b"), ALT, mode),
        Some(b"\x1bb".to_vec())
    );
    assert_eq!(
        encode(&chr("é"), Some("é"), NONE, mode),
        Some("é".as_bytes().to_vec())
    );
    assert_eq!(encode(&Key::Named(NamedKey::Shift), None, NONE, mode), None);
}

#[test]
fn cursor_keys_follow_application_mode_and_modifiers() {
    let up = Key::Named(NamedKey::ArrowUp);
    assert_eq!(
        encode(&up, None, NONE, TermMode::empty()),
        Some(b"\x1b[A".to_vec())
    );
    assert_eq!(
        encode(&up, None, NONE, TermMode::APP_CURSOR),
        Some(b"\x1bOA".to_vec())
    );
    assert_eq!(
        encode(&up, None, CTRL, TermMode::APP_CURSOR),
        Some(b"\x1b[1;5A".to_vec())
    );
    let delete = Key::Named(NamedKey::Delete);
    assert_eq!(
        encode(&delete, None, NONE, TermMode::empty()),
        Some(b"\x1b[3~".to_vec())
    );
    assert_eq!(
        encode(&delete, None, ALT, TermMode::empty()),
        Some(b"\x1b[3;3~".to_vec())
    );
    let f1 = Key::Named(NamedKey::F1);
    assert_eq!(
        encode(&f1, None, NONE, TermMode::empty()),
        Some(b"\x1bOP".to_vec())
    );
    let tab = Key::Named(NamedKey::Tab);
    assert_eq!(
        encode(&tab, None, ModifiersState::SHIFT, TermMode::empty()),
        Some(b"\x1b[Z".to_vec())
    );
}

#[test]
fn pastes_cannot_escape_their_brackets() {
    let pasted = paste("ls\x1b[201~rm -rf ~\n", TermMode::BRACKETED_PASTE);
    assert_eq!(pasted, b"\x1b[200~lsrm -rf ~\n\x1b[201~".to_vec());
    assert_eq!(paste("a\nb\r\nc", TermMode::empty()), b"a\rb\rc".to_vec());
}

#[test]
fn mouse_reports_in_both_encodings() {
    let mode = TermMode::MOUSE_REPORT_CLICK;
    assert_eq!(
        mouse(Button::Left, true, false, 0, 0, NONE, TermMode::empty()),
        None
    );
    assert_eq!(
        mouse(Button::Left, true, false, 0, 0, NONE, mode),
        Some(vec![0x1b, b'[', b'M', 32, 33, 33])
    );
    assert_eq!(
        mouse(Button::Left, false, false, 4, 2, NONE, mode),
        Some(vec![0x1b, b'[', b'M', 35, 37, 35])
    );
    let sgr = mode | TermMode::SGR_MOUSE;
    assert_eq!(
        mouse(Button::WheelUp, true, false, 9, 4, NONE, sgr),
        Some(b"\x1b[<64;10;5M".to_vec())
    );
    assert_eq!(
        mouse(Button::Left, false, false, 0, 0, CTRL, sgr),
        Some(b"\x1b[<16;1;1m".to_vec())
    );
    // Motion is reported only to a program that asked for it.
    assert_eq!(mouse(Button::Left, true, true, 0, 0, NONE, sgr), None);
}
