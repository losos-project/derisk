//! Which action a key chord is bound to.

mod sequences;

use derisk_actions::{
    action::{Action, LayoutKind},
    keys::{Key, Modifier, Modifiers, binding},
};
use derisk_geom::snap::Direction;

fn super_key() -> Modifiers {
    Modifiers::default().with(Modifier::Super)
}

#[test]
fn super_chords_map_to_actions() {
    assert_eq!(
        binding(super_key(), Key::Arrow(Direction::Left)),
        Some(Action::Nudge {
            window: None,
            direction: Direction::Left
        })
    );
    assert_eq!(
        binding(super_key(), Key::Digit(3)),
        Some(Action::SwitchWorkspace { workspace: 3 })
    );
    let shifted = super_key().with(Modifier::Shift);
    assert_eq!(
        binding(shifted, Key::Digit(2)),
        Some(Action::MoveToWorkspace {
            window: None,
            workspace: 2
        })
    );
    assert_eq!(
        binding(super_key(), Key::Letter('m')),
        Some(Action::SetLayout {
            layout: LayoutKind::Monocle
        })
    );
    assert_eq!(
        binding(shifted, Key::Letter('m')),
        Some(Action::SetLayout {
            layout: LayoutKind::Tall
        })
    );
    assert_eq!(binding(super_key(), Key::Digit(0)), None);
}

#[test]
fn plain_keys_reach_clients() {
    assert_eq!(binding(Modifiers::default(), Key::Letter('q')), None);
    assert_eq!(
        binding(Modifiers::default(), Key::Arrow(Direction::Up)),
        None
    );
    let ctrl_super = super_key().with(Modifier::Ctrl);
    assert_eq!(binding(ctrl_super, Key::Letter('q')), None);
}

#[test]
fn alt_tab_cycles_focus() {
    let alt = Modifiers::default().with(Modifier::Alt);
    assert_eq!(binding(alt, Key::Tab), Some(Action::FocusNext));
    let alt_shift = alt.with(Modifier::Shift);
    assert_eq!(binding(alt_shift, Key::Tab), Some(Action::FocusPrevious));
}

#[test]
fn rebound_shortcuts_move_and_free_their_chord() {
    use derisk_actions::keys::binding_with;
    use derisk_settings_model::{Keys, Shortcut, Shortcuts};
    let mut shortcuts = Shortcuts::default();
    shortcuts.set(Shortcut::Close, Keys::parse("Ctrl+Alt+W"));
    shortcuts.set(Shortcut::Float, None);
    let ctrl_alt = Modifiers::default()
        .with(Modifier::Ctrl)
        .with(Modifier::Alt);
    assert_eq!(
        binding_with(&shortcuts, ctrl_alt, Key::Letter('w')),
        Some(Action::Close { window: None })
    );
    assert_eq!(
        binding_with(&shortcuts, super_key(), Key::Letter('q')),
        None
    );
    assert_eq!(
        binding_with(&shortcuts, super_key(), Key::Letter('f')),
        None
    );
    // The fixed families still work.
    assert_eq!(
        binding_with(&shortcuts, super_key(), Key::Digit(4)),
        Some(Action::SwitchWorkspace { workspace: 4 })
    );
}

#[test]
fn new_single_chords_and_families() {
    use derisk_settings_model::KeyName;
    let alt = Modifiers::default().with(Modifier::Alt);
    assert_eq!(
        binding(alt, Key::Other(KeyName::Function(4))),
        Some(Action::Close { window: None })
    );
    assert_eq!(
        binding(Modifiers::default(), Key::Other(KeyName::Print)),
        Some(Action::Screenshot)
    );
    assert_eq!(
        binding(super_key(), Key::Letter('d')),
        Some(Action::ShowDesktop)
    );
    assert_eq!(
        binding(super_key(), Key::Other(KeyName::Slash)),
        Some(Action::ShortcutHelp { visible: None })
    );
    let super_ctrl = super_key().with(Modifier::Ctrl);
    assert_eq!(
        binding(super_ctrl, Key::Arrow(Direction::Right)),
        Some(Action::StepWorkspace {
            by: 1,
            carry_window: false
        })
    );
    let carry = super_ctrl.with(Modifier::Shift);
    assert_eq!(
        binding(carry, Key::Arrow(Direction::Left)),
        Some(Action::StepWorkspace {
            by: -1,
            carry_window: true
        })
    );
}

#[test]
fn super_enter_opens_the_terminal_and_shift_promotes() {
    assert_eq!(
        binding(super_key(), Key::Enter),
        Some(Action::Launch {
            app: "org.derisk.terminal.desktop".into()
        })
    );
    let shifted = super_key().with(Modifier::Shift);
    assert_eq!(binding(shifted, Key::Enter), Some(Action::Promote));
    // Ctrl+Alt+T was the terminal's before; it is free now.
    let ctrl_alt = Modifiers::default()
        .with(Modifier::Ctrl)
        .with(Modifier::Alt);
    assert_eq!(binding(ctrl_alt, Key::Letter('t')), None);
}
