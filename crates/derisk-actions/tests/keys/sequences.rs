//! Keys that depend on the ones before them: a tap of Super, and sequences
//! of two chords.

use derisk_actions::{
    action::Action,
    keys::{Key, Modifiers, SuperTap, binding},
};
use derisk_geom::snap::Direction;

use super::super_key;

#[test]
fn super_tap_only_without_other_keys() {
    let mut tap = SuperTap::default();
    assert!(!tap.key(true, true));
    assert!(tap.key(true, false));

    assert!(!tap.key(true, true));
    assert!(!tap.key(false, true));
    assert!(!tap.key(true, false));

    assert!(!tap.key(true, true));
    tap.cancel();
    assert!(!tap.key(true, false));
}

#[test]
fn a_sequence_waits_for_its_second_key_and_holds_the_keyboard() {
    use derisk_actions::keys::{Sequence, Step};
    use derisk_geom::snap::SnapZone;
    use derisk_settings_model::Shortcuts;
    let shortcuts = Shortcuts::default();
    let mut seq = Sequence::default();
    assert_eq!(
        seq.press(&shortcuts, super_key(), Key::Letter('w')),
        Step::Pending
    );
    assert!(seq.is_pending());
    assert_eq!(
        seq.press(
            &shortcuts,
            Modifiers::default(),
            Key::Arrow(Direction::Left)
        ),
        Step::Action(Action::Snap {
            window: None,
            zone: SnapZone::Left
        })
    );
    assert!(!seq.is_pending());
    // A key that continues nothing ends the sequence, and is not typed.
    seq.press(&shortcuts, super_key(), Key::Letter('w'));
    assert_eq!(
        seq.press(&shortcuts, Modifiers::default(), Key::Letter('y')),
        Step::Cancelled
    );
    // Escape takes a sequence back.
    seq.press(&shortcuts, super_key(), Key::Letter('x'));
    assert_eq!(
        seq.press(&shortcuts, Modifiers::default(), Key::Escape),
        Step::Cancelled
    );
    // Plain typing is the window's.
    assert_eq!(
        seq.press(&shortcuts, Modifiers::default(), Key::Letter('w')),
        Step::Unbound
    );
}

#[test]
fn session_keys_ask_before_ending_the_session() {
    use derisk_actions::{
        keys::{Sequence, Step},
        systemd::SessionOp,
    };
    use derisk_settings_model::Shortcuts;
    let shortcuts = Shortcuts::default();
    let mut seq = Sequence::default();
    seq.press(&shortcuts, super_key(), Key::Letter('x'));
    assert_eq!(
        seq.press(&shortcuts, Modifiers::default(), Key::Letter('p')),
        Step::Action(Action::ConfirmSession {
            op: SessionOp::PowerOff
        })
    );
    assert_eq!(
        binding(super_key(), Key::Letter('l')),
        Some(Action::Session {
            op: SessionOp::Lock,
            confirmed: false
        })
    );
}
