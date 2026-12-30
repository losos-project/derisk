//! What may be asked of which device.

use std::io::ErrorKind;

use super::*;

#[test]
fn only_a_virtual_terminal_is_asked() {
    // A character device of another kind, and no device at all.
    for path in ["/dev/null", "/proc/self/exe"] {
        let refused = VirtualTerminals::of(File::open(path).unwrap()).unwrap_err();
        assert_eq!(refused.kind(), ErrorKind::InvalidInput, "{path}");
    }
}

#[test]
fn the_terminal_on_the_screen_is_open() {
    // Only root, on a machine with virtual terminals, can ask.
    let Ok(terminals) = VirtualTerminals::open() else {
        return;
    };
    let state = terminals.state().unwrap();
    assert_ne!(state.active, 0);
    if state.active < 16 {
        assert_ne!(state.open & (1 << state.active), 0);
    }
}

#[test]
fn what_is_no_terminal_controls_no_session() {
    let null = File::open("/dev/null").unwrap();
    let refused = take_controlling_terminal(&null).unwrap_err();
    assert_eq!(refused.raw_os_error(), Some(libc::ENOTTY));
}
